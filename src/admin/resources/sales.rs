use halogen::form::{Form, FormData, Repeater, Select, TableColumn, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::db::Json;
use laravel::model::create;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::{Customer, Product, Sale, SalePolicy, User};

/// Satu baris barang di form penjualan.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct SaleLine {
    pub product_id: i64,
    pub quantity: i32,
}

/// Isi form yang tidak disimpan sebagai kolom `sales`.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct SaleInput {
    pub lines: Json<Vec<SaleLine>>,
}

#[halogen::resource(
    model = Sale,
    policy = SalePolicy,
    input = SaleInput,
    view = true,
    record_title_attribute = Sale::number
)]
impl SaleResource {
    async fn create_using(data: FormData<Sale>, user: &User) -> laravel::Result<Sale> {
        create!(Sale {
            number: next_number().await?,
            customer_id: data.get(Sale::customer_id).unwrap_or_default(),
            user_id: user.id as i64,
            total: Decimal::default(),
        })
        .await
    }

    fn form(form: Form<Sale>) -> Form<Sale> {
        form.components((
            Select::relationship(Sale::customer_id, Customer::name).searchable(),
            Repeater::new(SaleInput::lines)
                .schema(|line: Form<SaleLine>| {
                    line.components((
                        Select::relationship(SaleLine::product_id, Product::name)
                            .searchable()
                            .required(),
                        TextInput::new(SaleLine::quantity).required().min_value(1),
                    ))
                })
                .table([TableColumn::new("Barang"), TableColumn::new("Jumlah")])
                .min_items(1)
                .add_action_label("Tambah barang")
                .column_span_full(),
        ))
    }

    fn table(table: Table<Sale>) -> Table<Sale> {
        table.columns((
            TextColumn::new(Sale::number).searchable().sortable(),
            TextColumn::new(Sale::total).money("IDR").sortable(),
        ))
    }
}

/// Nomor berikutnya dari id penjualan terakhir.
async fn next_number() -> laravel::Result<String> {
    let last = Sale::query().order_by(Sale::id.desc()).first().await?;
    Ok(format!("INV-{:06}", last.map_or(0, |sale| sale.id) + 1))
}
