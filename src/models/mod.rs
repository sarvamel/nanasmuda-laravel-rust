//! Coupon and redemption records.
//!
//! One model per file. `CouponKind` types a column of `Coupon`, so it lives in
//! `coupon.rs`.

mod coupon;
mod redemption;

pub use coupon::{Coupon, CouponKind};
pub use redemption::Redemption;
