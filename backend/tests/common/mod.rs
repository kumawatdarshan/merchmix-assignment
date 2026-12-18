//! Shared harness for API integration tests.
//!
//! The pieces work together like this:
//!
//! - [`app::spawn_app`] boots the real Axum router on an ephemeral port with a
//!   fresh in-memory SQLite database (migrations included), so every test is
//!   fully isolated while still exercising the whole HTTP stack.
//! - [`auth`] adds helpers on [`app::TestApp`] for seeding users and walking
//!   the login -> 2FA -> bearer-token flow.
//! - [`fixtures`] wraps the above as `rstest` fixtures.
//! - [`strategies`] provides `proptest` strategies for domain-shaped input.
//! - [`mocks`] provides `wiremock` helpers for stubbing outbound HTTP
//!   dependencies.
//!
//! # Writing a test
//!
//! Create a new file such as `tests/tasks.rs` that starts with `mod common;`
//! and then use the harness:
//!
//! ```ignore
//! mod common;
//!
//! use common::fixtures::TestContext;
//! use rstest::rstest;
//!
//! #[rstest]
//! #[tokio::test]
//! #[awt]
//! async fn admin_can_create_task(#[future] ctx: TestContext) {
//!     // `ctx.app`, `ctx.admin_token` and `ctx.staff_token` are ready to use.
//! }
//! ```
//!
//! Attribute order matters for async fixtures: `#[rstest]`, then
//! `#[tokio::test]`, then `#[awt]`.

#![allow(dead_code)]

pub mod app;
pub mod auth;
pub mod fixtures;
pub mod mocks;
pub mod strategies;
pub mod tasks;
