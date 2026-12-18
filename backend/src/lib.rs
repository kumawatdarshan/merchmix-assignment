pub mod auth;
pub mod cache;
pub mod controller;
pub mod db;
pub mod error;
pub mod models;
pub mod openapi;
pub mod routes;
pub mod telemetry;

use axum::Router;
use cache::Cache;
use secrecy::SecretString;
use sqlx::SqlitePool;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub jwt_secret: SecretString,
    pub cache: Option<Cache>,
}

impl AppState {
    pub fn new(pool: SqlitePool, jwt_secret: impl Into<SecretString>) -> Self {
        Self {
            pool,
            jwt_secret: jwt_secret.into(),
            cache: None,
        }
    }

    pub fn with_cache(mut self, cache: Cache) -> Self {
        self.cache = Some(cache);
        self
    }
}

pub fn build_app(state: AppState) -> Router {
    let openapi = openapi::ApiDoc::openapi();

    routes::router(state)
        .merge(SwaggerUi::new("/api-docs").url("/api-docs/openapi.json", openapi))
        .layer(TraceLayer::new_for_http())
}
