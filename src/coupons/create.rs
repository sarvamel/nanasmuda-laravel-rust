use laravel::model::create;

use crate::error::{CouponError, CouponResult};
use crate::models::Coupon;
use crate::support::NewCoupon;

use super::CouponEngine;

impl CouponEngine {
    /// Create a coupon. The code is trimmed and uppercased, and duplicate codes
    /// are rejected before the insert (the unique index covers the race).
    pub async fn create(&self, input: NewCoupon) -> CouponResult<Coupon> {
        input.validate()?;

        let code = input.normalized_code()?;

        if Coupon::query().filter(Coupon::code.eq(code.as_str())).exists().await? {
            return Err(CouponError::AlreadyExists(code));
        }

        let coupon = create!(Coupon {
            code: code.clone(),
            kind: input.kind,
            value: input.value,
            currency: input.currency,
            min_subtotal: input.min_subtotal,
            max_discount: input.max_discount,
            starts_at: input.starts_at,
            ends_at: input.ends_at,
            usage_limit_total: input.usage_limit_total,
            usage_limit_per_user: input.usage_limit_per_user,
            active: input.active,
        })
        .await;

        match coupon {
            Ok(coupon) => Ok(coupon),
            Err(error) => {
                let exists = Coupon::query()
                    .filter(Coupon::code.eq(code.as_str()))
                    .exists()
                    .await
                    .unwrap_or(false);

                if exists {
                    Err(CouponError::AlreadyExists(code))
                } else {
                    Err(CouponError::Database(error))
                }
            }
        }
    }
}
