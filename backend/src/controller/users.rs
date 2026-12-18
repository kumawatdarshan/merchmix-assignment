use crate::{
    AppState,
    auth::{auth_cache_key, hash_password, unix_timestamp},
    error::{ApiError, ErrorResponse},
    models::{
        ADMIN_EMAIL, ADMIN_NAME, ADMIN_PASSWORD, STAFF_EMAIL, STAFF_NAME, STAFF_PASSWORD, SeedUser,
        SeedUsersResponse,
    },
};
use axum::{Json, extract::State};
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/seed/users",
    tag = "Users",
    responses(
        (status = 200, description = "Seeded users", body = SeedUsersResponse),
        (status = 500, description = "Database error", body = ErrorResponse)
    )
)]
#[tracing::instrument(name = "seed_users", skip(state))]
pub async fn seed_users(
    State(state): State<AppState>,
) -> Result<Json<SeedUsersResponse>, ApiError> {
    let now = unix_timestamp();
    let mut transaction = state.pool.begin().await?;

    let seed_data = [
        (ADMIN_NAME, ADMIN_EMAIL, ADMIN_PASSWORD, "admin"),
        (STAFF_NAME, STAFF_EMAIL, STAFF_PASSWORD, "staff"),
    ];

    for (full_name, email, password, role) in seed_data {
        let (hashed_password, salt) = hash_password(password)?;

        sqlx::query(
            r#"
            INSERT INTO users (
                id, full_name, email, hashed_password, salt, role, created_at, updated_at
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(email) DO UPDATE SET
                full_name = excluded.full_name,
                hashed_password = excluded.hashed_password,
                salt = excluded.salt,
                role = excluded.role,
                updated_at = excluded.updated_at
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
        .execute(&mut *transaction)
        .await?;
    }

    transaction.commit().await?;

    // Seeding can change roles or passwords, so drop the cached identities.
    if let Some(cache) = &state.cache {
        for email in [ADMIN_EMAIL, STAFF_EMAIL] {
            cache.del(&auth_cache_key(email)).await;
        }
    }

    let users = sqlx::query_as::<_, SeedUser>(
        r#"
        SELECT id, full_name, email, role
        FROM users
        WHERE email IN (?, ?)
        ORDER BY CASE role WHEN 'admin' THEN 0 ELSE 1 END
        "#,
    )
    .bind(ADMIN_EMAIL)
    .bind(STAFF_EMAIL)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(SeedUsersResponse { users }))
}
