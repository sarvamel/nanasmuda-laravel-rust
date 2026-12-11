use super::CouponEngine;

impl CouponEngine {
    /// The currency a fixed coupon uses when none is passed.
    pub fn default_currency(&self) -> &str {
        &self.default_currency
    }
}
