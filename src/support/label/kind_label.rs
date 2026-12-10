use crate::models::CouponKind;

pub(crate) fn kind_label(kind: CouponKind) -> &'static str {
    match kind {
        CouponKind::Percent => "percent",
        CouponKind::Fixed => "fixed",
    }
}
