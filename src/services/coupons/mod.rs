//! The coupon engine: validation, redemption, and revocation.

use laravel::config::Section;
use laravel::container::singleton;

use crate::config::NanasmudaConfig;

mod check_usage;
mod create;
mod default_currency;
mod discount_at;
mod discount_for;
mod find;
mod integration;
mod redeem;
mod revoke;
mod set_active;
mod update_terms;
mod validate;

/// Validates, redeems, and revokes coupons.
///
/// Resolve the engine from the container (`Inject<CouponEngine>`) or build one
/// with [`CouponEngine::new`]. The service provider registers a singleton that
/// reads `NANASMUDA_DEFAULT_CURRENCY`.
#[derive(Clone, Debug)]
pub struct CouponEngine {
    default_currency: String,
}

impl CouponEngine {
    /// Build an engine. `default_currency` is the currency the console uses when
    /// `--amount` is passed without `--currency`.
    pub fn new(default_currency: impl Into<String>) -> Self {
        Self {
            default_currency: default_currency.into().trim().to_ascii_uppercase(),
        }
    }
}

#[singleton]
async fn coupon_engine(config: Section<NanasmudaConfig>) -> laravel::Result<CouponEngine> {
    Ok(CouponEngine::new(config.default_currency.clone()))
}
