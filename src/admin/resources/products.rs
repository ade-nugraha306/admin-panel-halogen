use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};
use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{Table, TextColumn};

use crate::admin::actions::AdjustStock;
use crate::models::{Product, ProductPolicy};

#[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::sku)
                .label("SKU")
                .required()
                .max_length(32)
                .unique(),
            TextInput::new(Product::cost_price)
                .label("Harga beli")
                .prefix("Rp")
                .required()
                .min_value(0.0),
            TextInput::new(Product::sell_price)
                .label("Harga jual")
                .prefix("Rp")
                .required()
                .min_value(0.0),
            TextInput::new(Product::reorder_level)
                .label("Batas stok menipis")
                .min_value(0)
                .suffix("unit"),
            Toggle::new(Product::is_active).label("Aktif"),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name)
                .description(Product::sku)
                .sortable()
                .searchable(),
            TextColumn::new(Product::stock).numeric(0).sortable(),
            TextColumn::new(Product::sell_price).money("IDR").sortable(),
        ))
    }
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<AdjustStock>()
            .group(ActionGroup::new().add::<EditAction>().add::<DeleteAction>())
    }
}
