pub mod actions;
pub mod dashboard;
pub mod resources;

use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .database_transactions()
        .resource::<resources::ProductResource>()
        .resource::<resources::CustomerResource>()
        .resource::<resources::SaleResource>()
        .renderer::<halogen_react::React>()
        .dashboard::<dashboard::AdminDashboard>()
}
