mod product;
mod stock_movement;
mod user;

pub use product::{Product, ProductFactory, ProductPolicy};
pub use stock_movement::StockMovement;
pub use user::{User, UserFactory};
