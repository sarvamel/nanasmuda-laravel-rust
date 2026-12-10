//! Coupons, redemptions, and the input used to create a coupon.

use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::error::{CouponError, CouponResult};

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

/// One use of a coupon.
#[model(table = "nanasmuda_redemptions")]
pub struct Redemption {
    /// The primary key.
    pub id: i64,
    /// The coupon that was used.
    pub coupon_id: i64,
    /// The kind of record that used the coupon, such as `user` or `order`.
    pub owner_type: String,
    /// The key of the record that used the coupon.
    pub owner_id: i64,
    /// The subtotal the discount applied to, in minor units.
    pub subtotal: i64,
    /// The discount that was granted, in minor units.
    pub discount: i64,
    /// The currency of the subtotal.
    pub currency: String,
    /// When the coupon was redeemed.
    pub redeemed_at: Timestamp,
    /// When the redemption was revoked, if it was.
    pub revoked_at: Option<Timestamp>,
    /// When the redemption was created.
    pub created_at: Timestamp,
    /// When the redemption was last updated.
    pub updated_at: Timestamp,
}

/// The record a coupon is redeemed for, used to enforce per-user limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Redeemer {
    /// The kind of record, such as `user`.
    pub class: String,
    /// The record's key.
    pub id: i64,
}

impl Redeemer {
    /// Build a redeemer from a class name and a key.
    pub fn new(class: impl Into<String>, id: i64) -> Self {
        Self {
            class: class.into(),
            id,
        }
    }
}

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

/// Trim a code and convert it to uppercase.
pub(crate) fn normalize_code(code: &str) -> CouponResult<String> {
    let code = code.trim().to_ascii_uppercase();

    if code.is_empty() || code.len() > 255 {
        return Err(CouponError::InvalidCode);
    }

    Ok(code)
}
