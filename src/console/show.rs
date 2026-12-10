use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::CouponEngine;
use crate::models::Redemption;
use crate::support::kind_label;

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
