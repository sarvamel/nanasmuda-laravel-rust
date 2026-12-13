use laravel::model::update;
use laravel::{db, now};

use crate::error::{CouponError, CouponResult};
use crate::events::CouponRevoked;
use crate::models::{Coupon, Redemption};

use super::CouponEngine;

impl CouponEngine {
    /// Revoke a redemption and decrement the coupon's counter.
    ///
    /// Revoking twice is an error, so a retried refund does not decrement the
    /// counter twice.
    pub async fn revoke(&self, redemption_id: i64) -> CouponResult<()> {
        let outcome = db::transaction(async |_| -> laravel::Result<i64> {
            let mut redemption = Redemption::query()
                .filter(Redemption::id.eq(redemption_id))
                .lock_for_update()
                .first()
                .await?
                .ok_or(CouponError::RedemptionNotFound(redemption_id))?;

            if redemption.revoked_at.is_some() {
                return Err(CouponError::AlreadyRevoked(redemption_id).into());
            }

            update!(redemption {
                revoked_at: now().timestamp()
            })
            .await?;

            Coupon::query()
                .filter(Coupon::id.eq(redemption.coupon_id))
                .decrement(Coupon::times_redeemed, 1)
                .await?;

            Ok(redemption.coupon_id)
        })
        .await;

        match outcome {
            Ok(coupon_id) => {
                CouponRevoked {
                    coupon_id,
                    redemption_id,
                }
                .dispatch()
                .await?;

                Ok(())
            }
            Err(error) => match error.downcast_ref::<CouponError>() {
                Some(error) => Err(error.clone()),
                None => Err(CouponError::Database(error)),
            },
        }
    }
}
