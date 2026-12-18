//! `rstest` fixtures built on top of the harness.
//!
//! Async fixtures must be consumed with `#[awt]` (and `#[future]` on the
//! parameter) after `#[tokio::test]`.

use rstest::fixture;

use super::app::{TestApp, spawn_app};

/// A freshly booted app with an empty database.
#[fixture]
pub async fn app() -> TestApp {
    spawn_app().await
}

/// A freshly booted app with the admin/staff users already seeded.
#[fixture]
pub async fn seeded_app() -> TestApp {
    let app = spawn_app().await;
    app.seed_users().await;
    app
}

/// App plus ready-to-use bearer tokens for the seeded users.
pub struct TestContext {
    pub app: TestApp,
    pub admin_token: String,
    pub staff_token: String,
}

/// Everything a typical API test needs in one fixture.
#[fixture]
pub async fn ctx() -> TestContext {
    let app = spawn_app().await;
    let admin_token = app.admin_token().await;
    let staff_token = app.staff_token().await;

    TestContext {
        app,
        admin_token,
        staff_token,
    }
}
