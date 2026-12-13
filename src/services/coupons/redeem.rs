use laravel::model::{create, update};
use laravel::{db, now};

use crate::error::{CouponError, CouponResult};
use crate::events::CouponRedeemed;
use crate::models::{Coupon, Redemption};
use crate::support::{AppliedDiscount, Money, Redeemer, normalize_code};

use super::CouponEngine;
use super::check_usage::check_usage;

impl CouponEngine {
    /// Validate a coupon and record a redemption in one transaction.
    ///
    /// The coupon row is locked with `SELECT ... FOR UPDATE`, so two concurrent
    /// redemptions cannot both pass the usage limits. SQLite serializes writers
    /// instead of locking rows.
    pub async fn redeem(
        &self,
        code: &str,
        subtotal: &Money,
        redeemer: Option<&Redeemer>,
    ) -> CouponResult<AppliedDiscount> {
        let code = normalize_code(code)?;
        subtotal.check()?;

        if let Some(redeemer) = redeemer
            && redeemer.class.trim().is_empty()
        {
            return Err(CouponError::InvalidRedeemer);
        }

        let outcome = db::transaction(async |_| -> laravel::Result<AppliedDiscount> {
            let mut coupon = Coupon::query()
                .filter(Coupon::code.eq(code.as_str()))
                .lock_for_update()
                .first()
                .await?
                .ok_or_else(|| CouponError::NotFound(code.clone()))?;

            let discount = self.discount_at(&coupon, subtotal, now().timestamp())?;

            check_usage(&coupon, redeemer).await?;

            let (owner_type, owner_id) = match redeemer {
                Some(redeemer) => (redeemer.class.clone(), redeemer.id),
                None => (String::from("guest"), 0),
            };

            let redemption = create!(Redemption {
                coupon_id: coupon.id,
                owner_type,
                owner_id,
                subtotal: subtotal.amount,
                discount,
                currency: subtotal.currency.clone(),
                redeemed_at: now().timestamp(),
                revoked_at: None,
            })
            .await?;

            update!(coupon { times_redeemed += 1 }).await?;

            Ok(AppliedDiscount::new(&coupon, subtotal, discount, Some(redemption.id)))
        })
        .await;

        match outcome {
            Ok(applied) => {
                if let Some(redemption_id) = applied.redemption_id {
                    CouponRedeemed {
                        coupon_id: applied.coupon_id,
                        redemption_id,
                        discount: applied.discount,
                    }
                    .dispatch()
                    .await?;
                }

                Ok(applied)
            }
            Err(error) => match error.downcast_ref::<CouponError>() {
                Some(error) => Err(error.clone()),
                None => Err(CouponError::Database(error)),
            },
        }
    }
}
