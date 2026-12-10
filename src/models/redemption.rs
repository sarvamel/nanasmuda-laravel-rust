use laravel::model::model;
use laravel::time::Timestamp;

/// One use of a coupon.
#[model(table = "nanasmuda_redemptions")]
pub struct Redemption {
    /// The primary key.
    pub id: i64,
    /// The coupon that was used.
    pub coupon_id: i64,
    /// The kind of record that used the coupon, such as `user` or `order`.
    pub owner_type: String,
    /// The key of the record that used the coupon.
    pub owner_id: i64,
    /// The subtotal the discount applied to, in minor units.
    pub subtotal: i64,
    /// The discount that was granted, in minor units.
    pub discount: i64,
    /// The currency of the subtotal.
    pub currency: String,
    /// When the coupon was redeemed.
    pub redeemed_at: Timestamp,
    /// When the redemption was revoked, if it was.
    pub revoked_at: Option<Timestamp>,
    /// When the redemption was created.
    pub created_at: Timestamp,
    /// When the redemption was last updated.
    pub updated_at: Timestamp,
}
