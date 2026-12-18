//! Spins up the real application against an isolated database.

use std::{net::SocketAddr, time::Duration};

use assignment::{AppState, build_app, db};
use reqwest::Client;
use sqlx::SqlitePool;
use tokio::{net::TcpListener, task::JoinHandle};

/// Fixed JWT secret so tests can mint or reason about tokens predictably.
pub const TEST_JWT_SECRET: &str = "integration-test-secret";

/// A running instance of the API backed by an isolated in-memory database.
///
/// Dropping it aborts the background server task.
pub struct TestApp {
    pub addr: SocketAddr,
    pub client: Client,
    /// Direct database access for setup or assertions the API does not expose.
    pub pool: SqlitePool,
    server: JoinHandle<()>,
}

impl TestApp {
    pub fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    /// Builds an absolute URL for `path`, e.g. `app.url("/tasks")`.
    pub fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url(), path)
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {
        self.server.abort();
    }
}

/// Boots the real router on an ephemeral port against a fresh in-memory
/// SQLite database with all migrations applied.
pub async fn spawn_app() -> TestApp {
    let pool = db::connect("sqlite::memory:")
        .await
        .expect("failed to connect to the test database");
    db::init(&pool).await.expect("failed to run migrations");

    let app = build_app(AppState::new(pool.clone(), TEST_JWT_SECRET));

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("failed to bind an ephemeral port");
    let addr = listener
        .local_addr()
        .expect("failed to read the listener address");

    let server = tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("test server failed");
    });

    let client = Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .expect("failed to build the test HTTP client");

    TestApp {
        addr,
        client,
        pool,
        server,
    }
}
