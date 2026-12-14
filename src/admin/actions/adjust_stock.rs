use halogen::form::{TextInput, Textarea};
use halogen::{Action, ActionDefinition, ActionResult, Input};
use laravel::auth::{Ability, Access};
use serde::{Deserialize, Serialize};

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, StockMovement, User};
use laravel::model::create;

#[derive(Input, Serialize, Deserialize)]
pub struct AdjustStockInput {
    /// What the action's modal asks for.
    pub delta: i32,
    pub note: Option<String>,
}

/// Runs on the product of its row, for the users whom its policy lets edit it.
#[derive(Action)]
pub struct AdjustStock;

impl Action<ProductResource> for AdjustStock {
    type Input = AdjustStockInput;

    fn definition(
        definition: ActionDefinition<Product, AdjustStockInput>,
    ) -> ActionDefinition<Product, AdjustStockInput> {
        definition.schema((
            TextInput::new(AdjustStockInput::delta)
                .label("Perubahan stok")
                .required(),
            Textarea::new(AdjustStockInput::note).label("Catatan"),
        ))
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ability::check(ProductPolicy::update, Some(user), product).await
    }

    async fn handle(product: &mut Product, user: &User, input: AdjustStockInput) -> laravel::Result<ActionResult> {
        if input.delta == 0 {
            return Err(laravel::abort_with(409, "Perubahan stok tidak boleh 0."));
        }
        if product.stock + input.delta < 0 {
            return Err(laravel::abort_with(409, "Stok tidak mencukupi."));
        }

        product.increment(Product::stock, input.delta).await?;

        create!(StockMovement {
            product_id: product.id,
            user_id: user.id as i64,
            delta: input.delta,
            balance_after: product.stock,
            note: input.note,
        })
        .await?;

        Ok(ActionResult::success(format!(
            "Stok {} sekarang {}.",
            product.name, product.stock
        )))
    }
}
