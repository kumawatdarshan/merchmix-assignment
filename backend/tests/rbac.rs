use assignment::{
    AppState,
    auth::{create_access_token, hash_password, unix_timestamp},
    build_app, db,
    models::{ADMIN_EMAIL, STAFF_EMAIL, User},
};
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use tower::ServiceExt;
use uuid::Uuid;

const JWT_SECRET: &str = "test-secret";
const SECOND_STAFF_EMAIL: &str = "q@example.com";

struct TestApp {
    app: Router,
    pool: SqlitePool,
}

async fn setup() -> TestApp {
    let pool = db::connect("sqlite::memory:").await.unwrap();
    db::init(&pool).await.unwrap();

    insert_user(&pool, "Admin", ADMIN_EMAIL, "Admin123!", "admin").await;
    insert_user(&pool, "James Bond", STAFF_EMAIL, "Bond123!", "staff").await;
    insert_user(&pool, "Q Branch", SECOND_STAFF_EMAIL, "Bond123!", "staff").await;

    let app = build_app(AppState::new(pool.clone(), JWT_SECRET));
    TestApp { app, pool }
}

async fn insert_user(pool: &SqlitePool, full_name: &str, email: &str, password: &str, role: &str) {
    let (hashed_password, salt) = hash_password(password).unwrap();
    let now = unix_timestamp();

    sqlx::query(
        r#"
        INSERT INTO users (
            id, full_name, email, hashed_password, salt, role, created_at, updated_at
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(full_name)
    .bind(email)
    .bind(hashed_password)
    .bind(salt)
    .bind(role)
    .bind(now)
    .bind(now)
    .execute(pool)
    .await
    .unwrap();
}

async fn token_for(pool: &SqlitePool, email: &str) -> String {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = ?")
        .bind(email)
        .fetch_one(pool)
        .await
        .unwrap();

    create_access_token(&user, JWT_SECRET).unwrap()
}

async fn call(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);

    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }

    let body = match body {
        Some(body) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(body.to_string())
        }
        None => Body::empty(),
    };

    let response = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };

    (status, json)
}

#[tokio::test]
async fn unauthenticated_and_staff_users_cannot_create_or_assign_tasks() {
    let test_app = setup().await;
    let staff_token = token_for(&test_app.pool, STAFF_EMAIL).await;

    let (status, _) = call(
        &test_app.app,
        Method::POST,
        "/tasks",
        None,
        Some(json!({ "title": "unauthenticated" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = call(
        &test_app.app,
        Method::POST,
        "/tasks",
        Some(&staff_token),
        Some(json!({ "title": "staff cannot create" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = call(
        &test_app.app,
        Method::POST,
        "/tasks/assign",
        Some(&staff_token),
        Some(json!({ "task_ids": [] })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn admin_assigns_tasks_and_staff_only_see_their_own() {
    let test_app = setup().await;
    let admin_token = token_for(&test_app.pool, ADMIN_EMAIL).await;
    let james_token = token_for(&test_app.pool, STAFF_EMAIL).await;
    let q_token = token_for(&test_app.pool, SECOND_STAFF_EMAIL).await;

    let (status, james_task) = call(
        &test_app.app,
        Method::POST,
        "/tasks",
        Some(&admin_token),
        Some(json!({ "title": "James task", "priority": "high" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, q_task) = call(
        &test_app.app,
        Method::POST,
        "/tasks",
        Some(&admin_token),
        Some(json!({ "title": "Q task", "priority": "low" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let james_task_id = james_task["id"].as_str().unwrap();
    let q_task_id = q_task["id"].as_str().unwrap();

    let (status, _) = call(
        &test_app.app,
        Method::POST,
        "/tasks/assign",
        Some(&admin_token),
        Some(json!({
            "task_ids": [james_task_id],
            "assigned_to": STAFF_EMAIL
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = call(
        &test_app.app,
        Method::POST,
        "/tasks/assign",
        Some(&admin_token),
        Some(json!({
            "task_ids": [q_task_id],
            "assigned_to": SECOND_STAFF_EMAIL
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, james_view) = call(
        &test_app.app,
        Method::GET,
        "/tasks/view-my-tasks",
        Some(&james_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(james_view["summary"]["total_assigned_tasks"], 1);
    assert_eq!(james_view["tasks"][0]["title"], "James task");

    let (status, q_view) = call(
        &test_app.app,
        Method::GET,
        "/tasks/view-my-tasks",
        Some(&q_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(q_view["summary"]["total_assigned_tasks"], 1);
    assert_eq!(q_view["tasks"][0]["title"], "Q task");
}

#[tokio::test]
async fn database_role_is_authoritative_over_jwt_claim() {
    let test_app = setup().await;
    let admin_token = token_for(&test_app.pool, ADMIN_EMAIL).await;

    sqlx::query("UPDATE users SET role = 'staff' WHERE email = ?")
        .bind(ADMIN_EMAIL)
        .execute(&test_app.pool)
        .await
        .unwrap();

    let (status, _) = call(
        &test_app.app,
        Method::POST,
        "/tasks",
        Some(&admin_token),
        Some(json!({ "title": "stale admin token" })),
    )
    .await;

    assert_eq!(status, StatusCode::FORBIDDEN);
}
