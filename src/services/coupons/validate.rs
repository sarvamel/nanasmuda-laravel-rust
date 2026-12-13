use laravel::now;

use crate::error::CouponResult;
use crate::support::{AppliedDiscount, Money, Redeemer};

use super::CouponEngine;
use super::check_usage::check_usage;

impl CouponEngine {
    /// Check that a coupon can be used and return the discount without recording
    /// a redemption. Use it to preview a cart before checkout.
    pub async fn validate(
        &self,
        code: &str,
        subtotal: &Money,
        redeemer: Option<&Redeemer>,
    ) -> CouponResult<AppliedDiscount> {
        let coupon = self.find(code).await?;
        let discount = self.discount_at(&coupon, subtotal, now().timestamp())?;

        check_usage(&coupon, redeemer).await?;

        Ok(AppliedDiscount::new(&coupon, subtotal, discount, None))
    }
}
