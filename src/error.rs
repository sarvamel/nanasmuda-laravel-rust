use laravel::errors::Status;
use laravel::time::Timestamp;

/// A `Result` whose error is [`CouponError`].
pub type CouponResult<T> = Result<T, CouponError>;

/// Why a coupon operation did not succeed.
///
/// The variants that describe an expected outcome carry an HTTP status, so a
/// handler can return the error with `?` and let Laravel render it.
#[derive(Clone, Debug, thiserror::Error, Status)]
pub enum CouponError {
    /// The code was empty after trimming.
    #[error("The coupon code can't be empty.")]
    #[status(422)]
    InvalidCode,

    /// The code already belongs to another coupon.
    #[error("Coupon `{0}` already exists.")]
    #[status(409)]
    AlreadyExists(String),

    /// No coupon has this code.
    #[error("Coupon `{0}` does not exist.")]
    #[status(404)]
    NotFound(String),

    /// The coupon exists but is switched off.
    #[error("Coupon `{0}` is not active.")]
    #[status(422)]
    Inactive(String),

    /// The coupon's start time is in the future.
    #[error("Coupon `{0}` is not valid before {1}.")]
    #[status(422)]
    NotStarted(String, Timestamp),

    /// The coupon's end time has passed.
    #[error("Coupon `{0}` expired at {1}.")]
    #[status(422)]
    Expired(String, Timestamp),

    /// The subtotal is below the coupon's minimum.
    #[error("Coupon `{0}` requires a subtotal of at least {1} minor units.")]
    #[status(422)]
    MinSubtotal(String, i64),

    /// The coupon reached its total redemption limit.
    #[error("Coupon `{0}` reached its total redemption limit.")]
    #[status(409)]
    UsageLimitReached(String),

    /// The redeemer reached the coupon's per-user limit.
    #[error("Coupon `{0}` allows at most {1} redemption(s) per redeemer.")]
    #[status(409)]
    PerUserLimitReached(String, i64),

    /// A per-user limit needs a redeemer, but the caller passed none.
    #[error("Coupon `{0}` limits redemptions per user and needs a redeemer.")]
    #[status(422)]
    RedeemerRequired(String),

    /// The coupon is for a different currency than the subtotal.
    #[error("Coupon `{0}` is for {1}, but the subtotal is in {2}.")]
    #[status(422)]
    CurrencyMismatch(String, String, String),

    /// A fixed-amount coupon was stored without a currency.
    #[error("Coupon `{0}` is a fixed amount and needs a currency.")]
    #[status(422)]
    MissingCurrency(String),

    /// An amount was negative.
    #[error("An amount must be zero or more, but it was {0}.")]
    #[status(422)]
    NegativeAmount(i64),

    /// A currency code was empty.
    #[error("A currency code can't be empty.")]
    #[status(422)]
    EmptyCurrency,

    /// A percentage fell outside 1–10000 basis points.
    #[error("A percentage must be 1 to 10000 basis points, but it was {0}.")]
    #[status(422)]
    InvalidPercent(i64),

    /// A value that must be positive was zero or negative.
    #[error("The value must be positive, but it was {0}.")]
    #[status(422)]
    InvalidValue(i64),

    /// A coupon ended before it started.
    #[error("A coupon's end must be after its start.")]
    #[status(422)]
    InvalidWindow,

    /// A redeemer's class name was empty.
    #[error("A redeemer needs a non-empty class name.")]
    #[status(422)]
    InvalidRedeemer,

    /// No redemption has this ID.
    #[error("Redemption {0} does not exist.")]
    #[status(404)]
    RedemptionNotFound(i64),

    /// The redemption was already revoked.
    #[error("Redemption {0} was already revoked.")]
    #[status(409)]
    AlreadyRevoked(i64),

    /// The database rejected the operation.
    #[error("The coupon store failed: {0}")]
    #[status(500)]
    Database(laravel::Error),
}

impl From<laravel::Error> for CouponError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}
