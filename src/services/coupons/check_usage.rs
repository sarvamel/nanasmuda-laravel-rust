use crate::error::{CouponError, CouponResult};
use crate::models::{Coupon, Redemption};
use crate::support::Redeemer;

pub(super) async fn check_usage(coupon: &Coupon, redeemer: Option<&Redeemer>) -> CouponResult<()> {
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
