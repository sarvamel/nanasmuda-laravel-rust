//! Integration tests for the coupon engine, the provider, and the commands.

mod common;

use laravel::container::resolve;
use laravel::prelude::{Dates, ToSpan};
use laravel::testing::prelude::*;

use nanasmuda_laravel::{Coupon, CouponEngine, CouponError, CouponTerms, Money, NewCoupon, Redeemer, Redemption};

fn subtotal(amount: i64) -> Money {
    Money::new(amount, "USD")
}

#[laravel::test(app = common::create)]
async fn percent_coupon_discounts_the_subtotal(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;

    let applied = engine.validate(" save10 ", &subtotal(10_000), None).await?;

    assert_eq!(applied.code, "SAVE10");
    assert_eq!(applied.discount, 1_000);
    assert_eq!(applied.total, 9_000);
    assert_eq!(applied.currency, "USD");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn percentages_round_half_up(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::percent("ROUND", 250)).await?;

    let applied = engine.validate("ROUND", &subtotal(100), None).await?;

    assert_eq!(applied.discount, 3);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_fixed_coupon_never_exceeds_the_subtotal(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::fixed("BIG", 5_000, "usd")).await?;

    let applied = engine.validate("BIG", &subtotal(3_000), None).await?;

    assert_eq!(applied.discount, 3_000);
    assert_eq!(applied.total, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn max_discount_caps_a_percentage(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine
        .create(NewCoupon::percent("HALF", 5_000).max_discount(2_000))
        .await?;

    let applied = engine.validate("HALF", &subtotal(10_000), None).await?;

    assert_eq!(applied.discount, 2_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_minimum_subtotal_is_enforced(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine
        .create(NewCoupon::percent("MIN", 1_000).min_subtotal(5_000))
        .await?;

    let error = engine.validate("MIN", &subtotal(4_999), None).await.unwrap_err();

    assert!(matches!(error, CouponError::MinSubtotal(_, 5_000)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn inactive_coupons_are_rejected(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::percent("OFF", 1_000).active(false)).await?;

    let error = engine.validate("OFF", &subtotal(10_000), None).await.unwrap_err();

    assert!(matches!(error, CouponError::Inactive(code) if code == "OFF"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn expired_coupons_are_rejected(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine
        .create(NewCoupon::percent("OLD", 1_000).ends_at(laravel::now().minus(1.days()).timestamp()))
        .await?;

    let error = engine.validate("OLD", &subtotal(10_000), None).await.unwrap_err();

    assert!(matches!(error, CouponError::Expired(code, _) if code == "OLD"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn coupons_that_start_later_are_rejected(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine
        .create(NewCoupon::percent("SOON", 1_000).starts_at(laravel::now().plus(1.days()).timestamp()))
        .await?;

    let error = engine.validate("SOON", &subtotal(10_000), None).await.unwrap_err();

    assert!(matches!(error, CouponError::NotStarted(code, _) if code == "SOON"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_fixed_coupon_must_match_the_subtotal_currency(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::fixed("EURO", 1_000, "EUR")).await?;

    let error = engine.validate("EURO", &subtotal(10_000), None).await.unwrap_err();

    assert!(matches!(error, CouponError::CurrencyMismatch(_, _, _)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_total_usage_limit_is_enforced(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::percent("ONCE", 1_000).usage_limit(1)).await?;

    engine.redeem("ONCE", &subtotal(10_000), None).await?;

    let error = engine.redeem("ONCE", &subtotal(10_000), None).await.unwrap_err();

    assert!(matches!(error, CouponError::UsageLimitReached(code) if code == "ONCE"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_per_user_limit_is_enforced(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine
        .create(NewCoupon::percent("EACH", 1_000).per_user_limit(1))
        .await?;

    let first = Redeemer::new("user", 1);
    let second = Redeemer::new("user", 2);

    engine.redeem("EACH", &subtotal(10_000), Some(&first)).await?;
    engine.redeem("EACH", &subtotal(10_000), Some(&second)).await?;

    let error = engine
        .redeem("EACH", &subtotal(10_000), Some(&first))
        .await
        .unwrap_err();

    assert!(matches!(error, CouponError::PerUserLimitReached(_, 1)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_per_user_limit_requires_a_redeemer(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine
        .create(NewCoupon::percent("EACH", 1_000).per_user_limit(1))
        .await?;

    let error = engine.validate("EACH", &subtotal(10_000), None).await.unwrap_err();

    assert!(matches!(error, CouponError::RedeemerRequired(code) if code == "EACH"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn redeeming_records_the_discount_and_increments_the_counter(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;
    let redeemer = Redeemer::new("order", 42);

    engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;

    let applied = engine.redeem("SAVE10", &subtotal(10_000), Some(&redeemer)).await?;

    let coupon = engine.find("SAVE10").await?;
    let redemption = Redemption::query()
        .filter(Redemption::coupon_id.eq(coupon.id))
        .first()
        .await?
        .expect("a redemption");

    assert_eq!(coupon.times_redeemed, 1);
    assert_eq!(redemption.owner_type, "order");
    assert_eq!(redemption.owner_id, 42);
    assert_eq!(redemption.discount, applied.discount);
    assert_eq!(redemption.currency, "USD");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn updating_terms_changes_the_value_and_window(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;

    let ends_at = laravel::now().plus(1.days()).timestamp();

    let updated = engine
        .update_terms(
            " save10 ",
            CouponTerms::percent(2_500).min_subtotal(5_000).ends_at(ends_at),
        )
        .await?;

    assert_eq!(updated.code, "SAVE10");
    assert_eq!(updated.value, 2_500);
    assert_eq!(updated.min_subtotal, 5_000);
    assert_eq!(updated.currency, None);
    assert!(updated.active);

    let applied = engine.validate("SAVE10", &subtotal(10_000), None).await?;

    assert_eq!(applied.discount, 2_500);

    let error = engine.validate("SAVE10", &subtotal(4_999), None).await.unwrap_err();

    assert!(matches!(error, CouponError::MinSubtotal(_, 5_000)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn updating_terms_keeps_the_counter_and_rejects_invalid_values(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;
    engine.redeem("SAVE10", &subtotal(10_000), None).await?;

    let error = engine
        .update_terms("SAVE10", CouponTerms::percent(20_000))
        .await
        .unwrap_err();

    assert!(matches!(error, CouponError::InvalidPercent(20_000)));

    let stored = engine.find("SAVE10").await?;

    assert_eq!(stored.value, 1_000);
    assert_eq!(stored.times_redeemed, 1);

    let updated = engine.update_terms("SAVE10", CouponTerms::percent(2_000)).await?;

    assert_eq!(updated.value, 2_000);
    assert_eq!(updated.times_redeemed, 1);

    let error = engine
        .update_terms("MISSING", CouponTerms::percent(1_000))
        .await
        .unwrap_err();

    assert!(matches!(error, CouponError::NotFound(_)));

    let error = engine
        .update_terms("SAVE10", CouponTerms::fixed(500, " "))
        .await
        .unwrap_err();

    assert!(matches!(error, CouponError::EmptyCurrency));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn revoking_restores_the_counter_and_rejects_a_second_revoke(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;
    engine.redeem("SAVE10", &subtotal(10_000), None).await?;

    let coupon = engine.find("SAVE10").await?;
    let redemption = Redemption::query()
        .filter(Redemption::coupon_id.eq(coupon.id))
        .first()
        .await?
        .expect("a redemption");

    engine.revoke(redemption.id).await?;

    let coupon = engine.find("SAVE10").await?;

    assert_eq!(coupon.times_redeemed, 0);

    let error = engine.revoke(redemption.id).await.unwrap_err();

    assert!(matches!(error, CouponError::AlreadyRevoked(id) if id == redemption.id));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_revoked_redemption_no_longer_counts_against_the_per_user_limit(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;
    let redeemer = Redeemer::new("user", 1);

    engine
        .create(NewCoupon::percent("EACH", 1_000).per_user_limit(1))
        .await?;

    engine.redeem("EACH", &subtotal(10_000), Some(&redeemer)).await?;

    let coupon = engine.find("EACH").await?;
    let redemption = Redemption::query()
        .filter(Redemption::coupon_id.eq(coupon.id))
        .first()
        .await?
        .expect("a redemption");

    engine.revoke(redemption.id).await?;
    engine.redeem("EACH", &subtotal(10_000), Some(&redeemer)).await?;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn duplicate_codes_are_rejected(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;

    let error = engine.create(NewCoupon::percent("save10", 2_000)).await.unwrap_err();

    assert!(matches!(error, CouponError::AlreadyExists(code) if code == "SAVE10"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn invalid_input_is_rejected_before_the_database(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    assert!(matches!(
        engine.create(NewCoupon::percent("", 1_000)).await.unwrap_err(),
        CouponError::InvalidCode
    ));
    assert!(matches!(
        engine.create(NewCoupon::percent("OVER", 10_001)).await.unwrap_err(),
        CouponError::InvalidPercent(10_001)
    ));
    assert!(matches!(
        engine.create(NewCoupon::fixed("ZERO", 0, "USD")).await.unwrap_err(),
        CouponError::InvalidValue(0)
    ));
    let starts_at = laravel::now().timestamp();

    assert!(matches!(
        engine
            .create(
                NewCoupon::percent("WINDOW", 1_000)
                    .starts_at(starts_at)
                    .ends_at(starts_at)
            )
            .await
            .unwrap_err(),
        CouponError::InvalidWindow
    ));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_negative_subtotal_is_rejected(_app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;

    let error = engine.validate("SAVE10", &subtotal(-1), None).await.unwrap_err();

    assert!(matches!(error, CouponError::NegativeAmount(-1)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_provider_registers_its_commands(app: Application) {
    app.command("nanasmuda:coupon:create SAVE10 --percent 10")
        .await
        .assert_successful()
        .assert_error_output_contains("Created coupon `SAVE10`");

    app.command("nanasmuda:coupon:list")
        .await
        .assert_successful()
        .assert_output_contains("SAVE10");
}

#[laravel::test(app = common::create)]
async fn the_provider_registers_its_scheduled_task(app: Application) {
    app.command("schedule:list")
        .await
        .assert_successful()
        .assert_output_contains("nanasmuda:prune");
}

#[laravel::test(app = common::create)]
async fn the_prune_command_deletes_expired_coupons(app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine
        .create(NewCoupon::percent("OLD", 1_000).ends_at(laravel::now().minus(1.days()).timestamp()))
        .await?;
    engine.create(NewCoupon::percent("LIVE", 1_000)).await?;

    app.command("nanasmuda:prune").await.assert_successful();

    assert!(matches!(
        engine.find("OLD").await.unwrap_err(),
        CouponError::NotFound(_)
    ));
    assert!(engine.find("LIVE").await.is_ok());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_show_command_prints_redemption_counts(app: Application) -> laravel::Result<()> {
    let engine = resolve::<CouponEngine>().await?;

    engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;
    engine.redeem("SAVE10", &subtotal(10_000), None).await?;

    app.command("nanasmuda:coupon:show SAVE10")
        .await
        .assert_successful()
        .assert_output_contains("Times redeemed:   1");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn models_are_reachable_through_the_package(_app: Application) -> laravel::Result<()> {
    let count = Coupon::query().count().await?;

    assert_eq!(count, 0);

    Ok(())
}
