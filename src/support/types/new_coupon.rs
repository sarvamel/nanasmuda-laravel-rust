use laravel::time::Timestamp;

use crate::error::{CouponError, CouponResult};
use crate::models::CouponKind;
use crate::support::normalize_code;

/// The values needed to create a coupon.
///
/// Build it with [`NewCoupon::percent`] or [`NewCoupon::fixed`], then chain the
/// setters for the limits and window you need.
#[derive(Clone, Debug)]
pub struct NewCoupon {
    /// The code customers type.
    pub code: String,
    /// Whether the value is a percentage or a fixed amount.
    pub kind: CouponKind,
    /// Basis points for a percentage, or minor units for a fixed amount.
    pub value: i64,
    /// The currency of a fixed amount.
    pub currency: Option<String>,
    /// The smallest subtotal the coupon applies to, in minor units.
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
    /// Whether the coupon starts active.
    pub active: bool,
}

impl NewCoupon {
    /// A percentage coupon. `basis_points` is a hundredth of a percent, so
    /// `1250` is 12.5%.
    pub fn percent(code: impl Into<String>, basis_points: i64) -> Self {
        Self {
            code: code.into(),
            kind: CouponKind::Percent,
            value: basis_points,
            currency: None,
            min_subtotal: 0,
            max_discount: None,
            starts_at: None,
            ends_at: None,
            usage_limit_total: None,
            usage_limit_per_user: None,
            active: true,
        }
    }

    /// A fixed-amount coupon. `amount` is in minor units.
    pub fn fixed(code: impl Into<String>, amount: i64, currency: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            kind: CouponKind::Fixed,
            value: amount,
            currency: Some(currency.into().trim().to_ascii_uppercase()),
            min_subtotal: 0,
            max_discount: None,
            starts_at: None,
            ends_at: None,
            usage_limit_total: None,
            usage_limit_per_user: None,
            active: true,
        }
    }

    /// Set the smallest subtotal the coupon applies to, in minor units.
    pub fn min_subtotal(mut self, amount: i64) -> Self {
        self.min_subtotal = amount;
        self
    }

    /// Cap the discount at `amount` minor units.
    pub fn max_discount(mut self, amount: i64) -> Self {
        self.max_discount = Some(amount);
        self
    }

    /// Set when the coupon becomes valid.
    pub fn starts_at(mut self, at: Timestamp) -> Self {
        self.starts_at = Some(at);
        self
    }

    /// Set when the coupon stops being valid.
    pub fn ends_at(mut self, at: Timestamp) -> Self {
        self.ends_at = Some(at);
        self
    }

    /// Limit the total number of redemptions.
    pub fn usage_limit(mut self, limit: i64) -> Self {
        self.usage_limit_total = Some(limit);
        self
    }

    /// Limit the number of redemptions for one redeemer.
    pub fn per_user_limit(mut self, limit: i64) -> Self {
        self.usage_limit_per_user = Some(limit);
        self
    }

    /// Set whether the coupon starts active.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Reject values that cannot make a useful coupon.
    pub(crate) fn validate(&self) -> CouponResult<()> {
        normalize_code(&self.code)?;

        match self.kind {
            CouponKind::Percent if self.value <= 0 || self.value > 10_000 => {
                return Err(CouponError::InvalidPercent(self.value));
            }
            CouponKind::Fixed if self.value <= 0 => {
                return Err(CouponError::InvalidValue(self.value));
            }
            CouponKind::Fixed if self.currency.is_none() => {
                return Err(CouponError::MissingCurrency(normalize_code(&self.code)?));
            }
            _ => {}
        }

        if let Some(currency) = &self.currency
            && currency.trim().is_empty()
        {
            return Err(CouponError::EmptyCurrency);
        }

        if self.min_subtotal < 0 {
            return Err(CouponError::NegativeAmount(self.min_subtotal));
        }

        if let Some(max) = self.max_discount
            && max < 0
        {
            return Err(CouponError::NegativeAmount(max));
        }

        if let Some(limit) = self.usage_limit_total
            && limit <= 0
        {
            return Err(CouponError::InvalidValue(limit));
        }

        if let Some(limit) = self.usage_limit_per_user
            && limit <= 0
        {
            return Err(CouponError::InvalidValue(limit));
        }

        if let (Some(starts), Some(ends)) = (self.starts_at, self.ends_at)
            && ends <= starts
        {
            return Err(CouponError::InvalidWindow);
        }

        Ok(())
    }

    /// The code as it is stored, or [`CouponError::InvalidCode`].
    pub(crate) fn normalized_code(&self) -> CouponResult<String> {
        normalize_code(&self.code)
    }
}
