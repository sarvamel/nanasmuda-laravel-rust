//! Monetary amounts in minor units.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{CouponError, CouponResult};

/// An amount in the smallest unit of a currency, such as cents for USD.
///
/// The currency is a free-form code, compared case-insensitively. The package
/// does not assume a number of decimal places; `10_00` and `1000` are the same
/// value only if your application says so.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Money {
    /// The amount in minor units.
    pub amount: i64,
    /// The currency code, such as `USD`.
    pub currency: String,
}

impl Money {
    /// Build an amount in minor units.
    ///
    /// The currency is trimmed and uppercased.
    pub fn new(amount: i64, currency: impl Into<String>) -> Self {
        Self {
            amount,
            currency: currency.into().trim().to_ascii_uppercase(),
        }
    }

    /// The amount in minor units.
    pub fn amount(&self) -> i64 {
        self.amount
    }

    /// The currency code.
    pub fn currency(&self) -> &str {
        &self.currency
    }

    /// Reject a negative amount or an empty currency.
    pub(crate) fn check(&self) -> CouponResult<()> {
        if self.amount < 0 {
            return Err(CouponError::NegativeAmount(self.amount));
        }

        if self.currency.trim().is_empty() {
            return Err(CouponError::EmptyCurrency);
        }

        Ok(())
    }
}

impl fmt::Display for Money {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.amount, self.currency)
    }
}
