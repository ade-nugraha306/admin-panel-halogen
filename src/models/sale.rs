use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{Customer, User};

/// Satu transaksi penjualan; langsung selesai saat dibuat.
#[model]
pub struct Sale {
    pub id: i64,
    /// Nomor penjualan yang tercetak di struk.
    pub number: String,
    pub customer_id: Option<i64>,
    /// Kasir yang mencatat penjualan.
    pub user_id: i64,
    #[default]
    pub status: String,
    pub total: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<Option<Customer>>,
}

halogen::columns!(Sale);

pub struct SalePolicy;

#[policy]
impl SalePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }
    pub fn view(_user: &User, _sale: &Sale) -> bool {
        true
    }
    pub fn create(_user: &User) -> bool {
        true
    }
    pub fn update(_user: &User, _sale: &Sale) -> Access {
        Access::deny("Penjualan tidak diubah; batalkan lalu catat ulang.")
    }
    pub fn delete(_user: &User, _sale: &Sale) -> Access {
        Access::deny("Penjualan tidak dihapus.")
    }
}
