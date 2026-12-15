use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sale_items", |table| {
            table.id();
            table.foreign_id("sale_id").constrained().restrict_on_delete();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.integer("quantity");
            table.decimal("unit_price", 10, 2);
            table.decimal("unit_cost", 10, 2);
            table.decimal("subtotal", 12, 2);
            table.timestamps();
        })
        .await
}
