//! `CustomerResource` lists, creates, edits and deletes customers, and keeps what a user sees of its
//! form and table in `tests/snapshots/customers.user.json`.

use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn customers_pass_the_smoke_test(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    // The users whom the policy denies, such as `[&viewer]`, once it denies anyone.
    assert_resource_smoke::<CustomerResource>(&app, &user, [], async || Customer::factory().create().await).await
}

#[laravel::test]
async fn customers_keep_their_schema(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    assert_schema_snapshot::<CustomerResource>(&user, "user").await
}
