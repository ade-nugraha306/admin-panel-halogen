use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sales", |table| {
            table.id();
            table.string("number").unique();
            table.foreign_id("customer_id").nullable().constrained().restrict_on_delete();
            table.foreign_id("user_id").constrained().restrict_on_delete(); // kasir
            table.string("status").default("completed");
            table.decimal("total", 12, 2);
            table.timestamps();
        })
        .await
}
