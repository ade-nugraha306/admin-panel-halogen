use laravel::auth::{Access, policy};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::User;

/// Barang yang disimpan dan dijual.
#[model]
pub struct Product {
    pub id: i64,
    pub name: String,
    /// Kode unik barang (stock-keeping unit).
    pub sku: String,
    pub cost_price: Decimal,
    pub sell_price: Decimal,
    /// Cache stok saat ini; hanya diubah lewat action.
    #[default]
    pub stock: i32,
    /// Batas stok menipis.
    #[default]
    pub reorder_level: i32,
    /// Produk nonaktif tidak dijual atau dipakai lagi, tapi riwayatnya tetap utuh.
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

halogen::columns!(Product);

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _product: &Product) -> bool {
        true
    }

    pub fn delete(_user: &User, product: &Product) -> Access {
        match product.stock {
            0 => Access::allow(),
            _ => Access::deny("Kosongkan stok sebelum menghapus produk."),
        }
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: fake.words(3),
            sku: format!("SKU-{}", fake.unique().alphanumeric(6).to_uppercase()),
            cost_price: fake.decimal(5..=100, 2),
            sell_price: fake.decimal(100..=500, 2),
        })
    }
}
