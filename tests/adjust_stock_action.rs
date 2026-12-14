//! `AdjustStock` runs on one product from its row in the table of `ProductResource`.

use app::admin::actions::{AdjustStock, AdjustStockInput};
use app::admin::resources::ProductResource;
use app::models::{Product, StockMovement, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn adjust_stock_adds_stock_and_writes_the_ledger(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?;

    app.halogen()
        .call_action::<ProductResource, AdjustStock>(product.id, AdjustStockInput { delta: 5, note: None })
        .acting_as(&user)
        .from(&app.halogen().index_url::<ProductResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, &format!("Stok {} sekarang 5.", product.name));

    let product = Product::find(product.id).await?.expect("product exists");
    assert_eq!(product.stock, 5);

    let movements = StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .get()
        .await?;
    assert_eq!(movements.len(), 1);
    assert_eq!(movements[0].delta, 5);
    assert_eq!(movements[0].balance_after, 5);

    Ok(())
}

#[laravel::test]
async fn adjust_stock_refuses_to_go_negative(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?; // stok 0

    let _ = app
        .halogen()
        .call_action::<ProductResource, AdjustStock>(product.id, AdjustStockInput { delta: -1, note: None })
        .acting_as(&user)
        .from(&app.halogen().index_url::<ProductResource>())
        .follow_redirects()
        .await;

    let product = Product::find(product.id).await?.expect("product exists");
    assert_eq!(product.stock, 0);
    assert_eq!(
        StockMovement::query()
            .filter(StockMovement::product_id.eq(product.id))
            .count()
            .await?,
        0
    );
    Ok(())
}
