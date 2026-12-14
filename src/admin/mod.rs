pub mod actions;
pub mod dashboard;
pub mod resources;

use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .resource::<resources::ProductResource>()
        .renderer::<halogen_react::React>()
        .dashboard::<dashboard::AdminDashboard>()
}
