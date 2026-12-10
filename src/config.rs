use laravel::config::Section;

/// Configuration for the package, read from `NANASMUDA_*` environment variables.
#[derive(Clone, Debug, Section)]
pub struct NanasmudaConfig {
    /// The currency used when a fixed coupon is created without one.
    #[env("NANASMUDA_DEFAULT_CURRENCY", default = "USD")]
    pub default_currency: String,
}
