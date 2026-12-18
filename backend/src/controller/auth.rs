use crate::{
    AppState,
    auth::{TOKEN_TTL_SECONDS, create_access_token, unix_timestamp, verify_password},
    error::{ApiError, ErrorResponse},
    models::{
        AuthResponse, LoginRequest, LoginResponse, TwoFactorChallenge, User, UserSummary,
        VerifyTwoFactorRequest,
    },
};
use axum::{Json, extract::State};
use secrecy::ExposeSecret;
use uuid::Uuid;

const CHALLENGE_TTL_SECONDS: i64 = 10 * 60;

#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "2FA challenge created", body = LoginResponse),
        (status = 400, description = "Missing credentials", body = ErrorResponse),
        (status = 401, description = "Invalid credentials", body = ErrorResponse)
    )
)]
#[tracing::instrument(name = "login", skip(state, payload), fields(email = %payload.email))]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let email = payload.email.trim().to_lowercase();

    if email.is_empty() || payload.password.expose_secret().is_empty() {
        return Err(ApiError::bad_request("email and password are required"));
    }

    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = ?")
        .bind(&email)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::unauthorized("invalid email or password"))?;

    if !verify_password(
        payload.password.expose_secret(),
        &user.hashed_password,
        &user.salt,
    )? {
        return Err(ApiError::unauthorized("invalid email or password"));
    }

    let now = unix_timestamp();
    let expires_at = now + CHALLENGE_TTL_SECONDS;
    let challenge_id = Uuid::new_v4().to_string();
    let code = generate_code();
    let subject = "Your verification code";
    let body = format!("Your verification code is {code}. It expires in 10 minutes.");

    let mut transaction = state.pool.begin().await?;

    sqlx::query(
        r#"
        INSERT INTO two_factor_challenges (id, user_id, code, expires_at, consumed, created_at)
        VALUES (?, ?, ?, ?, 0, ?)
        "#,
    )
    .bind(&challenge_id)
    .bind(&user.id)
    .bind(&code)
    .bind(expires_at)
    .bind(now)
    .execute(&mut *transaction)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO email_logs (to_email, subject, body, code, created_at)
        VALUES (?, ?, ?, ?, ?)
        "#,
    )
    .bind(&user.email)
    .bind(subject)
    .bind(&body)
    .bind(&code)
    .bind(now)
    .execute(&mut *transaction)
    .await?;

    transaction.commit().await?;

    Ok(Json(LoginResponse {
        challenge_id,
        email: user.email,
        expires_in: CHALLENGE_TTL_SECONDS,
        message: "Verification code sent".to_string(),
    }))
}

#[utoipa::path(
    post,
    path = "/auth/verify-2fa",
    tag = "Auth",
    request_body = VerifyTwoFactorRequest,
    responses(
        (status = 200, description = "JWT access token", body = AuthResponse),
        (status = 400, description = "Missing challenge or code", body = ErrorResponse),
        (status = 401, description = "Invalid or expired code", body = ErrorResponse)
    )
)]
#[tracing::instrument(name = "verify_two_factor", skip(state, payload))]
pub async fn verify_two_factor(
    State(state): State<AppState>,
    Json(payload): Json<VerifyTwoFactorRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    if payload.code.expose_secret().trim().is_empty() {
        return Err(ApiError::bad_request("verification code is required"));
    }

    let now = unix_timestamp();
    let mut transaction = state.pool.begin().await?;

    let challenge = if let Some(challenge_id) = payload.challenge_id.as_deref() {
        sqlx::query_as::<_, TwoFactorChallenge>(
            r#"
            SELECT id, user_id, code, expires_at, consumed
            FROM two_factor_challenges
            WHERE id = ?
            "#,
        )
        .bind(challenge_id)
        .fetch_optional(&mut *transaction)
        .await?
    } else if let Some(email) = payload.email.as_deref() {
        sqlx::query_as::<_, TwoFactorChallenge>(
            r#"
            SELECT c.id, c.user_id, c.code, c.expires_at, c.consumed
            FROM two_factor_challenges c
            JOIN users u ON u.id = c.user_id
            WHERE u.email = ?
            ORDER BY c.created_at DESC
            LIMIT 1
            "#,
        )
        .bind(email.trim().to_lowercase())
        .fetch_optional(&mut *transaction)
        .await?
    } else {
        return Err(ApiError::bad_request("challenge_id or email is required"));
    }
    .ok_or_else(|| ApiError::unauthorized("invalid or expired verification code"))?;

    if challenge.consumed != 0
        || challenge.expires_at < now
        || challenge.code != payload.code.expose_secret().trim()
    {
        return Err(ApiError::unauthorized(
            "invalid or expired verification code",
        ));
    }

    let update = sqlx::query(
        r#"
        UPDATE two_factor_challenges
        SET consumed = 1
        WHERE id = ? AND consumed = 0
        "#,
    )
    .bind(&challenge.id)
    .execute(&mut *transaction)
    .await?;

    if update.rows_affected() != 1 {
        return Err(ApiError::unauthorized(
            "invalid or expired verification code",
        ));
    }

    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
        .bind(&challenge.user_id)
        .fetch_one(&mut *transaction)
        .await?;

    transaction.commit().await?;

    let access_token = create_access_token(&user, state.jwt_secret.expose_secret())?;

    Ok(Json(AuthResponse {
        access_token,
        token_type: "Bearer",
        expires_in: TOKEN_TTL_SECONDS,
        user: UserSummary {
            email: user.email,
            role: user.role,
        },
    }))
}

fn generate_code() -> String {
    let value = Uuid::new_v4().as_u128();
    format!("{:06}", value % 1_000_000)
}
