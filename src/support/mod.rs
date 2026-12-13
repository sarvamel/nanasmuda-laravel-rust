//! Small shared functions and the package's value types.

mod code;
mod label;
mod types;

pub(crate) use code::normalize_code;
pub(crate) use label::kind_label;
pub use types::{AppliedDiscount, CouponTerms, Money, NewCoupon, Redeemer};
