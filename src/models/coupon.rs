use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// How a coupon reduces a subtotal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CouponKind {
    /// A percentage of the subtotal, stored in basis points.
    Percent,
    /// A fixed amount in minor units.
    Fixed,
}

/// A discount that a customer applies with a code.
#[model(table = "nanasmuda_coupons")]
pub struct Coupon {
    /// The primary key.
    pub id: i64,
    /// The normalized code, such as `SAVE10`.
    pub code: String,
    /// Whether the value is a percentage or a fixed amount.
    pub kind: CouponKind,
    /// Basis points for a percentage, or minor units for a fixed amount.
    pub value: i64,
    /// The currency of a fixed amount. `None` applies a percentage to any currency.
    pub currency: Option<String>,
    /// The smallest subtotal the coupon applies to, in minor units.
    #[default]
    pub min_subtotal: i64,
    /// The largest discount the coupon can give, in minor units.
    pub max_discount: Option<i64>,
    /// When the coupon becomes valid.
    pub starts_at: Option<Timestamp>,
    /// When the coupon stops being valid.
    pub ends_at: Option<Timestamp>,
    /// The total number of redemptions allowed.
    pub usage_limit_total: Option<i64>,
    /// The number of redemptions allowed for one redeemer.
    pub usage_limit_per_user: Option<i64>,
    /// How many times the coupon was redeemed, kept for reporting.
    #[default]
    pub times_redeemed: i64,
    /// Whether the coupon can be redeemed at all.
    #[default]
    pub active: bool,
    /// When the coupon was created.
    pub created_at: Timestamp,
    /// When the coupon was last updated.
    pub updated_at: Timestamp,
}
