use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct StockMovement {
    pub id: i64,
    pub product_id: i64,
    pub user_id: i64,
    pub delta: i32,
    pub balance_after: i32,
    pub note: Option<String>,
    pub sale_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
