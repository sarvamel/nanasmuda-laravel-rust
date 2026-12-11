use laravel::model::update;

use crate::error::{CouponError, CouponResult};
use crate::models::Coupon;
use crate::support::normalize_code;

use super::CouponEngine;

impl CouponEngine {
    /// Switch a coupon on or off and return it.
    pub async fn set_active(&self, code: &str, active: bool) -> CouponResult<Coupon> {
        let code = normalize_code(code)?;

        let mut coupon = Coupon::query()
            .filter(Coupon::code.eq(code.as_str()))
            .first()
            .await?
            .ok_or(CouponError::NotFound(code))?;

        if coupon.active != active {
            update!(coupon { active }).await?;
        }

        Ok(coupon)
    }
}
