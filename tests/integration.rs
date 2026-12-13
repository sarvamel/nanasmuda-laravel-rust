//! Contract test for the consumer integration surface.

mod common;

use laravel::Application;

use nanasmuda_laravel::{
    COUPON_COLUMN, COUPON_TABLE, CouponEngine, CouponId, HasCoupon, HasRedemption, Money, NewCoupon, REDEMPTION_COLUMN,
    REDEMPTION_TABLE, RedemptionId,
};

struct ConsumerOrderDiscount {
    coupon_id: Option<i64>,
    redemption_id: Option<i64>,
}

impl HasCoupon for ConsumerOrderDiscount {
    fn coupon_id(&self) -> Option<CouponId> {
        self.coupon_id.map(CouponId::new)
    }
}

impl HasRedemption for ConsumerOrderDiscount {
    fn redemption_id(&self) -> Option<RedemptionId> {
        self.redemption_id.map(RedemptionId::new)
    }
}

#[laravel::test(app = common::create)]
async fn resolves_a_coupon_and_redemption(_app: Application) -> laravel::Result<()> {
    let engine = CouponEngine::new("USD");
    engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;

    let applied = engine.redeem("SAVE10", &Money::new(10_000, "USD"), None).await?;
    let redemption_id = applied.redemption_id.expect("redemption recorded");

    let discount = ConsumerOrderDiscount {
        coupon_id: Some(applied.coupon_id),
        redemption_id: Some(redemption_id),
    };

    assert_eq!(
        engine.coupon_for(&discount).await?.expect("coupon for owner").code,
        "SAVE10"
    );
    assert_eq!(
        engine
            .redemption_for(&discount)
            .await?
            .expect("redemption for owner")
            .id,
        redemption_id
    );
    assert_eq!(
        engine
            .active_redemption(CouponId::new(applied.coupon_id))
            .await?
            .expect("active redemption")
            .id,
        redemption_id
    );
    assert_eq!(
        engine
            .find_coupon_by_id(CouponId::new(applied.coupon_id))
            .await?
            .expect("coupon by typed ID")
            .code,
        "SAVE10"
    );
    assert_eq!(COUPON_TABLE, "nanasmuda_coupons");
    assert_eq!(COUPON_COLUMN, "coupon_id");
    assert_eq!(REDEMPTION_TABLE, "nanasmuda_redemptions");
    assert_eq!(REDEMPTION_COLUMN, "redemption_id");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn revoking_clears_the_active_redemption(_app: Application) -> laravel::Result<()> {
    let engine = CouponEngine::new("USD");
    engine.create(NewCoupon::percent("SAVE10", 1_000)).await?;

    let applied = engine.redeem("SAVE10", &Money::new(10_000, "USD"), None).await?;
    let redemption_id = applied.redemption_id.expect("redemption recorded");

    engine.revoke(redemption_id).await?;

    assert!(
        engine
            .active_redemption(CouponId::new(applied.coupon_id))
            .await?
            .is_none()
    );
    assert!(
        engine
            .find_redemption(RedemptionId::new(redemption_id))
            .await?
            .expect("redemption by typed ID")
            .revoked_at
            .is_some()
    );

    Ok(())
}
