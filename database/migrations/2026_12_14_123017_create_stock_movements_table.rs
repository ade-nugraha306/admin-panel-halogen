use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_movements", |table| {
            table.id();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.foreign_id("user_id").constrained().restrict_on_delete();
            table.integer("delta");
            table.integer("balance_after");
            table.text("note").nullable();
            table.timestamps();

            table.index(["product_id", "created_at"]);
        })
        .await
}
