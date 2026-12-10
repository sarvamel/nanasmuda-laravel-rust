use laravel::console::{Console, command};

use crate::models::{Coupon, Redemption};

/// Show how often each coupon was used and how much it discounted.
#[command("nanasmuda:report")]
pub async fn report(console: &mut Console) -> laravel::Result<()> {
    let coupons = Coupon::query().order_by(Coupon::code).get().await?;

    if coupons.is_empty() {
        console.info("No coupons.");

        return Ok(());
    }

    let mut rows = Vec::new();

    for coupon in coupons {
        let discounted: Option<i64> = Redemption::query()
            .filter(Redemption::coupon_id.eq(coupon.id))
            .filter(Redemption::revoked_at.is_null())
            .sum(Redemption::discount)
            .await?;

        rows.push([
            coupon.code,
            coupon.times_redeemed.to_string(),
            discounted.unwrap_or(0).to_string(),
        ]);
    }

    console.table(["CODE", "REDEEMED", "DISCOUNTED"], rows);

    Ok(())
}
