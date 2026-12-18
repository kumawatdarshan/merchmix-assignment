use crate::{AppState, auth::auth_middleware, controller};
use axum::{
    Json, Router,
    extract::State,
    middleware,
    routing::{get, post},
};

pub fn router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/tasks", post(controller::tasks::create_task))
        .route("/tasks/assign", post(controller::tasks::assign_tasks))
        .route(
            "/tasks/view-my-tasks",
            get(controller::tasks::view_my_tasks),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/seed/users", post(controller::users::seed_users))
        .route("/auth/login", post(controller::auth::login))
        .route(
            "/auth/verify-2fa",
            post(controller::auth::verify_two_factor),
        )
        .route(
            "/dev/email-logs/latest",
            get(controller::dev::latest_email_log),
        )
        .merge(protected)
        .with_state(state)
}

async fn index() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": "Task API",
        "docs": "/api-docs",
        "endpoints": [
            "POST /seed/users",
            "POST /auth/login",
            "POST /auth/verify-2fa",
            "GET /dev/email-logs/latest",
            "POST /tasks",
            "POST /tasks/assign",
            "GET /tasks/view-my-tasks"
        ]
    }))
}

async fn health(State(state): State<AppState>) -> Json<serde_json::Value> {
    let redis = match &state.cache {
        Some(cache) => cache.ping().await,
        None => false,
    };

    Json(serde_json::json!({ "status": "ok", "redis": redis }))
}
