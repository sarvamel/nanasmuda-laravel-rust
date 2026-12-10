//! Console commands for creating, listing, disabling, and reporting coupons.

use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::prelude::{Dates, ToSpan};

use crate::CouponEngine;
use crate::models::{Coupon, CouponKind, NewCoupon, Redemption};

/// Create a percentage or fixed-amount coupon.
#[command("nanasmuda:coupon:create")]
pub async fn create(
    /// The code customers type.
    code: String,
    /// A percentage discount, such as 10 or 12.5.
    #[arg(long, value_name = "PERCENT")]
    percent: Option<f64>,
    /// A fixed discount in minor units, such as 500 for 5.00.
    #[arg(long, value_name = "MINOR")]
    amount: Option<i64>,
    /// The currency of a fixed discount. Defaults to NANASMUDA_DEFAULT_CURRENCY.
    #[arg(long)]
    currency: Option<String>,
    /// The smallest subtotal the coupon applies to, in minor units.
    #[arg(long, default_value_t = 0)]
    min_subtotal: i64,
    /// The largest discount the coupon can give, in minor units.
    #[arg(long)]
    max_discount: Option<i64>,
    /// The total number of redemptions allowed.
    #[arg(long)]
    usage_limit: Option<i64>,
    /// The number of redemptions allowed for one redeemer.
    #[arg(long)]
    per_user_limit: Option<i64>,
    /// Expire the coupon after this many days.
    #[arg(long, value_name = "DAYS")]
    days: Option<i64>,
    /// Create the coupon switched off.
    #[arg(long)]
    inactive: bool,
    engine: Inject<CouponEngine>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let mut coupon = match (percent, amount) {
        (Some(percent), None) => {
            if !(0.0..=100.0).contains(&percent) {
                console.error("--percent must be between 0 and 100.");

                return Ok(1);
            }

            NewCoupon::percent(code, (percent * 100.0).round() as i64)
        }
        (None, Some(amount)) => NewCoupon::fixed(
            code,
            amount,
            currency.unwrap_or_else(|| engine.default_currency().to_owned()),
        ),
        (Some(_), Some(_)) => {
            console.error("Pass either --percent or --amount, not both.");

            return Ok(1);
        }
        (None, None) => {
            console.error("Pass --percent or --amount.");

            return Ok(1);
        }
    };

    coupon = coupon.min_subtotal(min_subtotal).active(!inactive);

    if let Some(max) = max_discount {
        coupon = coupon.max_discount(max);
    }

    if let Some(limit) = usage_limit {
        coupon = coupon.usage_limit(limit);
    }

    if let Some(limit) = per_user_limit {
        coupon = coupon.per_user_limit(limit);
    }

    if let Some(days) = days {
        coupon = coupon.ends_at(laravel::now().plus(days.days()).timestamp());
    }

    match engine.create(coupon).await {
        Ok(coupon) => {
            console.success(format!("Created coupon `{}`.", coupon.code));

            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());

            Ok(1)
        }
    }
}

/// List coupons, newest codes last.
#[command("nanasmuda:coupon:list")]
pub async fn list(
    /// Include inactive and expired coupons.
    #[arg(long)]
    all: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let query = Coupon::query().order_by(Coupon::code);

    let coupons = if all {
        query.get().await?
    } else {
        query.filter(Coupon::active.eq(true)).get().await?
    };

    if coupons.is_empty() {
        console.info("No coupons.");

        return Ok(());
    }

    let rows = coupons
        .into_iter()
        .map(|coupon| {
            [
                coupon.code,
                kind_label(coupon.kind).to_owned(),
                coupon.value.to_string(),
                coupon.times_redeemed.to_string(),
                coupon.active.to_string(),
            ]
        })
        .collect::<Vec<_>>();

    console.table(["CODE", "KIND", "VALUE", "USED", "ACTIVE"], rows);

    Ok(())
}

/// Show one coupon and how many redemptions it has.
#[command("nanasmuda:coupon:show")]
pub async fn show(
    /// The coupon's code.
    code: String,
    engine: Inject<CouponEngine>,
    console: &mut Console,
) -> laravel::Result<u8> {
    match engine.find(&code).await {
        Ok(coupon) => {
            let used = Redemption::query()
                .filter(Redemption::coupon_id.eq(coupon.id))
                .filter(Redemption::revoked_at.is_null())
                .count()
                .await?;

            console.line(format!("Code:             {}", coupon.code));
            console.line(format!("Kind:             {}", kind_label(coupon.kind)));
            console.line(format!("Value:            {}", coupon.value));
            console.line(format!(
                "Currency:         {}",
                coupon.currency.as_deref().unwrap_or("any")
            ));
            console.line(format!("Minimum subtotal: {}", coupon.min_subtotal));
            console.line(format!(
                "Maximum discount: {}",
                coupon
                    .max_discount
                    .map(|max| max.to_string())
                    .unwrap_or_else(|| "none".to_owned())
            ));
            console.line(format!("Active:           {}", coupon.active));
            console.line(format!("Times redeemed:   {}", coupon.times_redeemed));
            console.line(format!("Live redemptions: {used}"));

            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());

            Ok(1)
        }
    }
}

/// Switch a coupon off so it can no longer be redeemed.
#[command("nanasmuda:coupon:disable")]
pub async fn disable(
    /// The coupon's code.
    code: String,
    engine: Inject<CouponEngine>,
    console: &mut Console,
) -> laravel::Result<u8> {
    match engine.set_active(&code, false).await {
        Ok(coupon) => {
            console.success(format!("Disabled coupon `{}`.", coupon.code));

            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());

            Ok(1)
        }
    }
}

/// Delete coupons whose end time has passed.
#[command("nanasmuda:prune")]
pub async fn prune(console: &mut Console) -> laravel::Result<()> {
    let deleted = Coupon::query()
        .filter(Coupon::ends_at.is_not_null() & Coupon::ends_at.lt(laravel::now()))
        .delete()
        .await?;

    console.success(format!("Pruned {deleted} expired coupon(s)."));

    Ok(())
}

/// Show how often each coupon was used and how much it discounted.
#[command("nanasmuda:report")]
pub async fn report(console: &mut Console) -> laravel::Result<()> {
    let coupons = Coupon::query().order_by(Coupon::code).get().await?;

    if coupons.is_empty() {
        console.info("No coupons.");

        return Ok(());
    }

    let mut rows = Vec::new();

    for coupon in coupons {
        let discounted: Option<i64> = Redemption::query()
            .filter(Redemption::coupon_id.eq(coupon.id))
            .filter(Redemption::revoked_at.is_null())
            .sum(Redemption::discount)
            .await?;

        rows.push([
            coupon.code,
            coupon.times_redeemed.to_string(),
            discounted.unwrap_or(0).to_string(),
        ]);
    }

    console.table(["CODE", "REDEEMED", "DISCOUNTED"], rows);

    Ok(())
}

fn kind_label(kind: CouponKind) -> &'static str {
    match kind {
        CouponKind::Percent => "percent",
        CouponKind::Fixed => "fixed",
    }
}
