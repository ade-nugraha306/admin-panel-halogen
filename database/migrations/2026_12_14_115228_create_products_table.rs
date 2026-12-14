use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name");
            table.string("sku").length(32).unique();
            table.decimal("cost_price", 10, 2);
            table.decimal("sell_price", 10, 2);
            table.integer("stock").default(0);
            table.integer("reorder_level").default(0);
            table.timestamps();
        })
        .await
}