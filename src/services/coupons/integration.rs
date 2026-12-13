use crate::error::CouponResult;
use crate::integration::{CouponId, HasCoupon, HasRedemption, RedemptionId};
use crate::models::{Coupon, Redemption};

use super::CouponEngine;

impl CouponEngine {
    /// Finds a coupon by typed ID.
    pub async fn find_coupon_by_id(&self, id: CouponId) -> CouponResult<Option<Coupon>> {
        Ok(Coupon::query().filter(Coupon::id.eq(id.get())).first().await?)
    }

    /// Looks up the coupon a consumer model refers to.
    pub async fn coupon_for(&self, owner: &impl HasCoupon) -> CouponResult<Option<Coupon>> {
        match owner.coupon_id() {
            Some(id) => self.find_coupon_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Finds a redemption by typed ID.
    pub async fn find_redemption(&self, id: RedemptionId) -> CouponResult<Option<Redemption>> {
        Ok(Redemption::query().filter(Redemption::id.eq(id.get())).first().await?)
    }

    /// Looks up the redemption a consumer model refers to.
    pub async fn redemption_for(&self, owner: &impl HasRedemption) -> CouponResult<Option<Redemption>> {
        match owner.redemption_id() {
            Some(id) => self.find_redemption(id).await,
            None => Ok(None),
        }
    }

    /// Finds the newest redemption of a coupon that was not revoked.
    pub async fn active_redemption(&self, coupon: CouponId) -> CouponResult<Option<Redemption>> {
        Ok(Redemption::query()
            .filter(Redemption::coupon_id.eq(coupon.get()))
            .filter(Redemption::revoked_at.is_null())
            .order_by(Redemption::id.desc())
            .first()
            .await?)
    }

    /// Loads several coupons in one query.
    pub async fn coupons_by_ids(&self, ids: &[CouponId]) -> CouponResult<Vec<Coupon>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Coupon::query()
            .filter(Coupon::id.is_in(raw))
            .order_by(Coupon::id)
            .get()
            .await?)
    }

    /// Loads several redemptions in one query.
    pub async fn redemptions_by_ids(&self, ids: &[RedemptionId]) -> CouponResult<Vec<Redemption>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Redemption::query()
            .filter(Redemption::id.is_in(raw))
            .order_by(Redemption::id)
            .get()
            .await?)
    }
}
