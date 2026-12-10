use laravel::console::{Console, command};

use crate::models::Coupon;
use crate::support::kind_label;

/// List coupons, newest codes last.
#[command("nanasmuda:coupon:list")]
pub async fn list(
    /// Include inactive and expired coupons.
    #[arg(long)]
    all: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let query = Coupon::query().order_by(Coupon::code);

    let coupons = if all {
        query.get().await?
    } else {
        query.filter(Coupon::active.eq(true)).get().await?
    };

    if coupons.is_empty() {
        console.info("No coupons.");

        return Ok(());
    }

    let rows = coupons
        .into_iter()
        .map(|coupon| {
            [
                coupon.code,
                kind_label(coupon.kind).to_owned(),
                coupon.value.to_string(),
                coupon.times_redeemed.to_string(),
                coupon.active.to_string(),
            ]
        })
        .collect::<Vec<_>>();

    console.table(["CODE", "KIND", "VALUE", "USED", "ACTIVE"], rows);

    Ok(())
}
