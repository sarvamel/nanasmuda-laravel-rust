use laravel::console::{Console, command};

use crate::models::Coupon;

/// Delete coupons whose end time has passed.
#[command("nanasmuda:prune")]
pub async fn prune(console: &mut Console) -> laravel::Result<()> {
    let deleted = Coupon::query()
        .filter(Coupon::ends_at.is_not_null() & Coupon::ends_at.lt(laravel::now()))
        .delete()
        .await?;

    console.success(format!("Pruned {deleted} expired coupon(s)."));

    Ok(())
}
