use crate::models::Coupon;
use crate::support::types::money::Money;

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
    /// The redemption that recorded the use. `None` when the discount was only
    /// validated.
    pub redemption_id: Option<i64>,
}

impl AppliedDiscount {
    pub(crate) fn new(coupon: &Coupon, subtotal: &Money, discount: i64, redemption_id: Option<i64>) -> Self {
        Self {
            coupon_id: coupon.id,
            code: coupon.code.clone(),
            subtotal: subtotal.amount,
            discount,
            total: subtotal.amount - discount,
            currency: subtotal.currency.clone(),
            redemption_id,
        }
    }
}
