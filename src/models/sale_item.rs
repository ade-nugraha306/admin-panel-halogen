use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

/// Satu baris barang pada penjualan, dengan harga yang disalin saat transaksi.
#[model]
pub struct SaleItem {
    pub id: i64,
    pub sale_id: i64,
    pub product_id: i64,
    pub quantity: i32,
    /// Harga jual per unit saat transaksi, bukan harga produk sekarang.
    pub unit_price: Decimal,
    /// Harga beli per unit saat transaksi, untuk menghitung laba.
    pub unit_cost: Decimal,
    pub subtotal: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
