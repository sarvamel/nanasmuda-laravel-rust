use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::prelude::{Dates, ToSpan};

use crate::CouponEngine;
use crate::support::NewCoupon;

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
