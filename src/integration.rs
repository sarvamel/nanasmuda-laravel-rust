//! The consumer integration surface for coupons and redemptions.

use laravel::db::schema::Blueprint;

/// The table that stores coupons.
pub const COUPON_TABLE: &str = "nanasmuda_coupons";
/// The reference column a consumer adds for a coupon.
pub const COUPON_COLUMN: &str = "coupon_id";
/// The table that stores redemptions.
pub const REDEMPTION_TABLE: &str = "nanasmuda_redemptions";
/// The reference column a consumer adds for a redemption.
pub const REDEMPTION_COLUMN: &str = "redemption_id";

/// A typed coupon identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CouponId(i64);

impl CouponId {
    /// Wraps a stored coupon ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<CouponId> for i64 {
    fn from(id: CouponId) -> Self {
        id.get()
    }
}

impl From<i64> for CouponId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A typed redemption identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RedemptionId(i64);

impl RedemptionId {
    /// Wraps a stored redemption ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<RedemptionId> for i64 {
    fn from(id: RedemptionId) -> Self {
        id.get()
    }
}

impl From<i64> for RedemptionId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A consumer model that refers to a coupon.
pub trait HasCoupon {
    /// The coupon the model refers to, when one is set.
    fn coupon_id(&self) -> Option<CouponId>;
}

/// A consumer model that refers to a redemption.
pub trait HasRedemption {
    /// The redemption the model refers to, when one is set.
    fn redemption_id(&self) -> Option<RedemptionId>;
}

/// Adds the indexed nullable coupon column to a consumer table.
pub fn coupon_column(table: &mut Blueprint) {
    table.big_integer(COUPON_COLUMN).nullable();
    table.index([COUPON_COLUMN]);
}

/// Adds the indexed nullable redemption column to a consumer table.
pub fn redemption_column(table: &mut Blueprint) {
    table.big_integer(REDEMPTION_COLUMN).nullable();
    table.index([REDEMPTION_COLUMN]);
}
