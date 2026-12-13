use laravel::time::Timestamp;

use crate::error::{CouponError, CouponResult};
use crate::models::CouponKind;

/// The adjustable terms of a coupon: its value, window, and limits.
///
/// Build it with [`CouponTerms::percent`] or [`CouponTerms::fixed`], chain the
/// setters you need, then pass it to
/// [`CouponEngine::update_terms`](crate::CouponEngine::update_terms) to replace
/// the stored terms. The code, the `active` flag, and the redemption counter
/// are not part of the terms.
#[derive(Clone, Debug)]
pub struct CouponTerms {
    /// Whether the value is a percentage or a fixed amount.
    pub kind: CouponKind,
    /// Basis points for a percentage, or minor units for a fixed amount.
    pub value: i64,
    /// The currency of a fixed amount. `None` applies a percentage to any currency.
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
}

impl CouponTerms {
    /// A percentage coupon. `basis_points` is a hundredth of a percent, so
    /// `1250` is 12.5%.
    pub fn percent(basis_points: i64) -> Self {
        Self {
            kind: CouponKind::Percent,
            value: basis_points,
            currency: None,
            min_subtotal: 0,
            max_discount: None,
            starts_at: None,
            ends_at: None,
            usage_limit_total: None,
            usage_limit_per_user: None,
        }
    }

    /// A fixed-amount coupon. `amount` is in minor units.
    pub fn fixed(amount: i64, currency: impl Into<String>) -> Self {
        Self {
            kind: CouponKind::Fixed,
            value: amount,
            currency: Some(currency.into().trim().to_ascii_uppercase()),
            min_subtotal: 0,
            max_discount: None,
            starts_at: None,
            ends_at: None,
            usage_limit_total: None,
            usage_limit_per_user: None,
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

    /// Reject terms that cannot make a useful coupon.
    ///
    /// `code` labels the coupon in errors that mention it.
    pub(crate) fn validate(&self, code: &str) -> CouponResult<()> {
        match self.kind {
            CouponKind::Percent if self.value <= 0 || self.value > 10_000 => {
                return Err(CouponError::InvalidPercent(self.value));
            }
            CouponKind::Fixed if self.value <= 0 => {
                return Err(CouponError::InvalidValue(self.value));
            }
            CouponKind::Fixed if self.currency.is_none() => {
                return Err(CouponError::MissingCurrency(code.to_owned()));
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
}
