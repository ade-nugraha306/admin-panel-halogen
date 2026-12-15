use laravel::auth::policy;

use crate::models::{Customer, User};

pub struct CustomerPolicy;

/// Lets every user who may open the admin panel manage customers. Narrow it to your rules.
#[policy]
impl CustomerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _record: &Customer) -> bool {
        true
    }

    pub fn delete(_user: &User, _record: &Customer) -> bool {
        true
    }
}
