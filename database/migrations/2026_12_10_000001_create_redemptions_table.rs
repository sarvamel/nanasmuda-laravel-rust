use laravel::db::Transaction;

/// Create the redemptions table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("nanasmuda_redemptions", |table| {
            table.id();
            table
                .foreign_id("coupon_id")
                .references("nanasmuda_coupons")
                .cascade_on_delete();
            table.string("owner_type");
            table.integer("owner_id");
            table.integer("subtotal");
            table.integer("discount");
            table.string("currency");
            table.timestamp("redeemed_at");
            table.timestamp("revoked_at").nullable();
            table.timestamps();

            table.index(["coupon_id", "owner_type", "owner_id"]);
        })
        .await
}
