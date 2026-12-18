use assignment::{AppState, build_app, cache::Cache, db};

#[tokio::main]
async fn main() {
    assignment::telemetry::init();

    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://todo.db".to_string());
    let pool = db::connect(&database_url)
        .await
        .expect("failed to connect to SQLite");
    db::init(&pool).await.expect("failed to initialize schema");

    let jwt_secret =
        std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev-secret-change-me".to_string());

    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let mut state = AppState::new(pool, jwt_secret);
    match Cache::connect(&redis_url).await {
        Ok(cache) => {
            tracing::info!(redis_url = %redis_url, "connected to redis");
            state = state.with_cache(cache);
        }
        Err(error) => {
            tracing::warn!(redis_url = %redis_url, error = %error, "redis unavailable, running without cache");
        }
    }

    let app = build_app(state);
    let addr = std::env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("failed to bind listener");

    tracing::info!(
        address = %listener.local_addr().expect("failed to read local address"),
        "Task API listening"
    );

    axum::serve(listener, app).await.expect("server failed");
}
