use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::CouponEngine;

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
