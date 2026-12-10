use crate::error::{CouponError, CouponResult};

/// Trim a code and convert it to uppercase.
pub(crate) fn normalize_code(code: &str) -> CouponResult<String> {
    let code = code.trim().to_ascii_uppercase();

    if code.is_empty() || code.len() > 255 {
        return Err(CouponError::InvalidCode);
    }

    Ok(code)
}
