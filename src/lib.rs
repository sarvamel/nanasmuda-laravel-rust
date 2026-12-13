//! Coupons and discounts for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! `NanasmudaServiceProvider` registers the package's configuration, migrations,
//! the [`CouponEngine`] service, and its console commands. Register it in your
//! application:
//!
//! ```no_run
//! use laravel::Application;
//! use nanasmuda_laravel::NanasmudaServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(NanasmudaServiceProvider);
//!     })
//!     .create();
//! ```
//!
//! Apply a code in a handler. The engine locks the coupon row, checks the
//! window, currency, minimum, and usage limits, then records the redemption in
//! one transaction:
//!
//! ```no_run
//! use laravel::container::Inject;
//! use nanasmuda_laravel::{CouponEngine, Money, Redeemer};
//!
//! async fn checkout(engine: Inject<CouponEngine>) -> laravel::Result<String> {
//!     let subtotal = Money::new(10_000, "USD");
//!     let redeemer = Redeemer::new("user", 7);
//!     let discount = engine.redeem("SAVE10", &subtotal, Some(&redeemer)).await?;
//!
//!     Ok(format!(
//!         "{} off, {} to pay",
//!         discount.discount, discount.total
//!     ))
//! }
//! ```
//!
//! [`CouponError`] carries an HTTP status, so a handler can return it with `?`
//! and let Laravel render the response.
//!
//! See `docs/` for configuration, the engine API, and the console commands.

mod config;
mod console;
mod error;
mod events;
mod integration;
mod models;
mod provider;
mod services;
mod support;

pub use config::NanasmudaConfig;
pub use error::{CouponError, CouponResult};
pub use events::{CouponRedeemed, CouponRevoked};
pub use integration::{
    COUPON_COLUMN, COUPON_TABLE, CouponId, HasCoupon, HasRedemption, REDEMPTION_COLUMN, REDEMPTION_TABLE, RedemptionId,
    coupon_column, redemption_column,
};
pub use models::{Coupon, CouponKind, Redemption};
pub use provider::NanasmudaServiceProvider;
pub use services::coupons::CouponEngine;
pub use support::{AppliedDiscount, CouponTerms, Money, NewCoupon, Redeemer};
