use laravel::model::update;

use crate::error::{CouponError, CouponResult};
use crate::models::Coupon;
use crate::support::{CouponTerms, normalize_code};

use super::CouponEngine;

impl CouponEngine {
    /// Replace a coupon's terms and return it.
    ///
    /// The code, the `active` flag, and the redemption counter stay as they
    /// are; `terms` becomes the coupon's value, window, and limits. The new
    /// terms are validated exactly like a new coupon, so an update cannot leave
    /// a coupon in a state `create` would reject.
    pub async fn update_terms(&self, code: &str, terms: CouponTerms) -> CouponResult<Coupon> {
        let code = normalize_code(code)?;

        terms.validate(&code)?;

        let mut coupon = Coupon::query()
            .filter(Coupon::code.eq(code.as_str()))
            .first()
            .await?
            .ok_or(CouponError::NotFound(code))?;

        update!(coupon {
            kind: terms.kind,
            value: terms.value,
            currency: terms.currency,
            min_subtotal: terms.min_subtotal,
            max_discount: terms.max_discount,
            starts_at: terms.starts_at,
            ends_at: terms.ends_at,
            usage_limit_total: terms.usage_limit_total,
            usage_limit_per_user: terms.usage_limit_per_user,
        })
        .await?;

        Ok(coupon)
    }
}
