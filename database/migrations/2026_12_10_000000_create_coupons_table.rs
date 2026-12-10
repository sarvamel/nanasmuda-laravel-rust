use laravel::db::Transaction;

/// Create the coupons table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("nanasmuda_coupons", |table| {
            table.id();
            table.string("code").unique();
            table.string("kind");
            table.integer("value");
            table.string("currency").nullable();
            table.integer("min_subtotal").default(0);
            table.integer("max_discount").nullable();
            table.timestamp("starts_at").nullable();
            table.timestamp("ends_at").nullable();
            table.integer("usage_limit_total").nullable();
            table.integer("usage_limit_per_user").nullable();
            table.integer("times_redeemed").default(0);
            table.boolean("active").default(true);
            table.timestamps();

            table.index(["active", "ends_at"]);
        })
        .await
}
