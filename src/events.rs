//! Coupon events dispatched after the write commits.

use laravel::event::Event;

/// A coupon was redeemed and the redemption was recorded.
#[derive(Clone, Debug, Event)]
pub struct CouponRedeemed {
    /// The coupon that was used.
    pub coupon_id: i64,
    /// The redemption that recorded the use.
    pub redemption_id: i64,
    /// The discount that was granted, in minor units.
    pub discount: i64,
}

/// A redemption was revoked.
#[derive(Clone, Debug, Event)]
pub struct CouponRevoked {
    /// The coupon the redemption belonged to.
    pub coupon_id: i64,
    /// The revoked redemption.
    pub redemption_id: i64,
}
