//! The coupon engine: validation, redemption, and revocation.

use laravel::config::Section;
use laravel::container::singleton;
use laravel::model::{create, update};
use laravel::time::Timestamp;
use laravel::{db, now};

use crate::config::NanasmudaConfig;
use crate::error::{CouponError, CouponResult};
use crate::models::{Coupon, CouponKind, NewCoupon, Redeemer, Redemption, normalize_code};
use crate::money::Money;

/// The discount a coupon grants for one subtotal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppliedDiscount {
    /// The coupon's primary key.
    pub coupon_id: i64,
    /// The normalized code.
    pub code: String,
    /// The subtotal the discount applied to, in minor units.
    pub subtotal: i64,
    /// The discount, in minor units.
    pub discount: i64,
    /// The subtotal after the discount, in minor units.
    pub total: i64,
    /// The currency of the subtotal.
    pub currency: String,
}

/// Validates, redeems, and revokes coupons.
///
/// Resolve the engine from the container (`Inject<CouponEngine>`) or build one
/// with [`CouponEngine::new`]. The service provider registers a singleton that
/// reads `NANASMUDA_DEFAULT_CURRENCY`.
#[derive(Clone, Debug)]
pub struct CouponEngine {
    default_currency: String,
}

impl CouponEngine {
    /// Build an engine. `default_currency` is the currency the console uses when
    /// `--amount` is passed without `--currency`.
    pub fn new(default_currency: impl Into<String>) -> Self {
        Self {
            default_currency: default_currency.into().trim().to_ascii_uppercase(),
        }
    }

    /// The currency a fixed coupon uses when none is passed.
    pub fn default_currency(&self) -> &str {
        &self.default_currency
    }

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

    /// Find a coupon by code without checking whether it can be used.
    pub async fn find(&self, code: &str) -> CouponResult<Coupon> {
        let code = normalize_code(code)?;

        Coupon::query()
            .filter(Coupon::code.eq(code.as_str()))
            .first()
            .await?
            .ok_or(CouponError::NotFound(code))
    }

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

        Ok(AppliedDiscount::new(&coupon, subtotal, discount))
    }

    /// The discount a coupon grants for `subtotal` at the current time.
    ///
    /// It checks the coupon's state, window, currency, and minimum subtotal, but
    /// not its usage limits, because those need a query. Use [`validate`](Self::validate)
    /// for the full check.
    pub fn discount_for(&self, coupon: &Coupon, subtotal: &Money) -> CouponResult<i64> {
        self.discount_at(coupon, subtotal, now().timestamp())
    }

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

            create!(Redemption {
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

            Ok(AppliedDiscount::new(&coupon, subtotal, discount))
        })
        .await;

        match outcome {
            Ok(applied) => Ok(applied),
            Err(error) => match error.downcast_ref::<CouponError>() {
                Some(error) => Err(error.clone()),
                None => Err(CouponError::Database(error)),
            },
        }
    }

    /// Revoke a redemption and decrement the coupon's counter.
    ///
    /// Revoking twice is an error, so a retried refund does not decrement the
    /// counter twice.
    pub async fn revoke(&self, redemption_id: i64) -> CouponResult<()> {
        let outcome = db::transaction(async |_| -> laravel::Result<()> {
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

            Ok(())
        })
        .await;

        match outcome {
            Ok(()) => Ok(()),
            Err(error) => match error.downcast_ref::<CouponError>() {
                Some(error) => Err(error.clone()),
                None => Err(CouponError::Database(error)),
            },
        }
    }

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

    fn discount_at(&self, coupon: &Coupon, subtotal: &Money, at: Timestamp) -> CouponResult<i64> {
        subtotal.check()?;

        if !coupon.active {
            return Err(CouponError::Inactive(coupon.code.clone()));
        }

        if let Some(starts_at) = coupon.starts_at
            && at < starts_at
        {
            return Err(CouponError::NotStarted(coupon.code.clone(), starts_at));
        }

        if let Some(ends_at) = coupon.ends_at
            && at >= ends_at
        {
            return Err(CouponError::Expired(coupon.code.clone(), ends_at));
        }

        match &coupon.currency {
            Some(currency) if !currency.eq_ignore_ascii_case(&subtotal.currency) => {
                return Err(CouponError::CurrencyMismatch(
                    coupon.code.clone(),
                    currency.clone(),
                    subtotal.currency.clone(),
                ));
            }
            None if coupon.kind == CouponKind::Fixed => {
                return Err(CouponError::MissingCurrency(coupon.code.clone()));
            }
            _ => {}
        }

        if subtotal.amount < coupon.min_subtotal {
            return Err(CouponError::MinSubtotal(coupon.code.clone(), coupon.min_subtotal));
        }

        let discount = match coupon.kind {
            CouponKind::Percent => percent_of(subtotal.amount, coupon.value),
            CouponKind::Fixed => coupon.value.min(subtotal.amount),
        };

        let discount = match coupon.max_discount {
            Some(max) => discount.min(max.max(0)),
            None => discount,
        };

        Ok(discount.clamp(0, subtotal.amount))
    }
}

impl AppliedDiscount {
    fn new(coupon: &Coupon, subtotal: &Money, discount: i64) -> Self {
        Self {
            coupon_id: coupon.id,
            code: coupon.code.clone(),
            subtotal: subtotal.amount,
            discount,
            total: subtotal.amount - discount,
            currency: subtotal.currency.clone(),
        }
    }
}

async fn check_usage(coupon: &Coupon, redeemer: Option<&Redeemer>) -> CouponResult<()> {
    if let Some(limit) = coupon.usage_limit_total
        && coupon.times_redeemed >= limit
    {
        return Err(CouponError::UsageLimitReached(coupon.code.clone()));
    }

    let Some(limit) = coupon.usage_limit_per_user else {
        return Ok(());
    };

    let Some(redeemer) = redeemer else {
        return Err(CouponError::RedeemerRequired(coupon.code.clone()));
    };

    if redeemer.class.trim().is_empty() {
        return Err(CouponError::InvalidRedeemer);
    }

    let used = Redemption::query()
        .filter(Redemption::coupon_id.eq(coupon.id))
        .filter(Redemption::owner_type.eq(redeemer.class.as_str()))
        .filter(Redemption::owner_id.eq(redeemer.id))
        .filter(Redemption::revoked_at.is_null())
        .count()
        .await?;

    if i64::try_from(used).unwrap_or(i64::MAX) >= limit {
        return Err(CouponError::PerUserLimitReached(coupon.code.clone(), limit));
    }

    Ok(())
}

/// `amount` times `basis_points`, rounded half up.
fn percent_of(amount: i64, basis_points: i64) -> i64 {
    if amount <= 0 || basis_points <= 0 {
        return 0;
    }

    let product = i128::from(amount) * i128::from(basis_points);
    let rounded = (product + 5_000) / 10_000;

    i64::try_from(rounded).unwrap_or(i64::MAX)
}

#[singleton]
async fn coupon_engine(config: Section<NanasmudaConfig>) -> laravel::Result<CouponEngine> {
    Ok(CouponEngine::new(config.default_currency.clone()))
}

#[cfg(test)]
mod tests {
    use super::percent_of;

    #[test]
    fn percentages_round_half_up() {
        assert_eq!(percent_of(100, 250), 3);
        assert_eq!(percent_of(100, 100), 1);
        assert_eq!(percent_of(9_999, 1_000), 1_000);
        assert_eq!(percent_of(1, 1), 0);
    }

    #[test]
    fn percentages_never_overflow() {
        assert_eq!(percent_of(i64::MAX, 10_000), i64::MAX);
    }
}
