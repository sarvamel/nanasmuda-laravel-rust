use crate::error::{CouponError, CouponResult};
use crate::models::Coupon;
use crate::support::normalize_code;

use super::CouponEngine;

impl CouponEngine {
    /// Find a coupon by code without checking whether it can be used.
    pub async fn find(&self, code: &str) -> CouponResult<Coupon> {
        let code = normalize_code(code)?;

        Coupon::query()
            .filter(Coupon::code.eq(code.as_str()))
            .first()
            .await?
            .ok_or(CouponError::NotFound(code))
    }
}
