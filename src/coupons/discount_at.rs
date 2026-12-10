use laravel::time::Timestamp;

use crate::error::{CouponError, CouponResult};
use crate::models::{Coupon, CouponKind};
use crate::support::Money;

use super::CouponEngine;

impl CouponEngine {
    pub(super) fn discount_at(&self, coupon: &Coupon, subtotal: &Money, at: Timestamp) -> CouponResult<i64> {
        subtotal.check()?;

        if !coupon.active {
            return Err(CouponError::Inactive(coupon.code.clone()));
        }

        if let Some(starts_at) = coupon.starts_at
            && at < starts_at
        {
            return Err(CouponError::NotStarted(coupon.code.clone(), starts_at));
        }

        if let Some(ends_at) = coupon.ends_at
            && at >= ends_at
        {
            return Err(CouponError::Expired(coupon.code.clone(), ends_at));
        }

        match &coupon.currency {
            Some(currency) if !currency.eq_ignore_ascii_case(&subtotal.currency) => {
                return Err(CouponError::CurrencyMismatch(
                    coupon.code.clone(),
                    currency.clone(),
                    subtotal.currency.clone(),
                ));
            }
            None if coupon.kind == CouponKind::Fixed => {
                return Err(CouponError::MissingCurrency(coupon.code.clone()));
            }
            _ => {}
        }

        if subtotal.amount < coupon.min_subtotal {
            return Err(CouponError::MinSubtotal(coupon.code.clone(), coupon.min_subtotal));
        }

        let discount = match coupon.kind {
            CouponKind::Percent => percent_of(subtotal.amount, coupon.value),
            CouponKind::Fixed => coupon.value.min(subtotal.amount),
        };

        let discount = match coupon.max_discount {
            Some(max) => discount.min(max.max(0)),
            None => discount,
        };

        Ok(discount.clamp(0, subtotal.amount))
    }
}

/// `amount` times `basis_points`, rounded half up.
fn percent_of(amount: i64, basis_points: i64) -> i64 {
    if amount <= 0 || basis_points <= 0 {
        return 0;
    }

    let product = i128::from(amount) * i128::from(basis_points);
    let rounded = (product + 5_000) / 10_000;

    i64::try_from(rounded).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::percent_of;

    #[test]
    fn percentages_round_half_up() {
        assert_eq!(percent_of(100, 250), 3);
        assert_eq!(percent_of(100, 100), 1);
        assert_eq!(percent_of(9_999, 1_000), 1_000);
        assert_eq!(percent_of(1, 1), 0);
    }

    #[test]
    fn percentages_never_overflow() {
        assert_eq!(percent_of(i64::MAX, 10_000), i64::MAX);
    }
}
