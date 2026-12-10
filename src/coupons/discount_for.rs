use laravel::now;

use crate::error::CouponResult;
use crate::models::Coupon;
use crate::support::Money;

use super::CouponEngine;

impl CouponEngine {
    /// The discount a coupon grants for `subtotal` at the current time.
    ///
    /// It checks the coupon's state, window, currency, and minimum subtotal, but
    /// not its usage limits, because those need a query. Use [`validate`](Self::validate)
    /// for the full check.
    pub fn discount_for(&self, coupon: &Coupon, subtotal: &Money) -> CouponResult<i64> {
        self.discount_at(coupon, subtotal, now().timestamp())
    }
}
