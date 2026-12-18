use crate::{AppState, error::ApiError, models::User};
use argon2::{Argon2, password_hash::SaltString};
use axum::{
    extract::{FromRequestParts, Request, State},
    http::{header, request::Parts},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use rand_core::OsRng;
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;

pub const TOKEN_TTL_SECONDS: usize = 60 * 60;

/// How long an authenticated user stays cached in Redis.
///
/// Kept short on purpose: cached users are not revalidated against the
/// database, so this bounds how long a deleted user or changed role can
/// outlive its database row.
pub const AUTH_CACHE_TTL_SECONDS: u64 = 5 * 60;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: String,
    pub email: String,
    pub role: String,
}

/// Whether the current request's user came from the cache.
#[derive(Clone, Copy, Debug)]
pub struct CacheHit(pub bool);

pub fn auth_cache_key(email: &str) -> String {
    format!("auth:user:{email}")
}

impl AuthUser {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
}

#[derive(Clone, Debug)]
pub struct AdminUser(pub AuthUser);

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Claims {
    sub: String,
    role: String,
    iat: usize,
    exp: usize,
}

pub fn hash_password(password: &str) -> Result<(String, String), ApiError> {
    let salt = SaltString::generate(&mut OsRng);
    let mut output = [0_u8; 32];

    Argon2::default()
        .hash_password_into(password.as_bytes(), salt.as_str().as_bytes(), &mut output)
        .map_err(|error| {
            tracing::error!(error = %error, "failed to hash password");
            ApiError::internal("failed to hash password")
        })?;

    Ok((hex::encode(output), salt.to_string()))
}

pub fn verify_password(
    password: &str,
    hashed_password: &str,
    salt: &str,
) -> Result<bool, ApiError> {
    if salt.is_empty() {
        return Ok(false);
    }

    let salt = SaltString::from_b64(salt).map_err(|error| {
        tracing::error!(error = %error, "invalid password salt");
        ApiError::internal("invalid password salt")
    })?;

    let stored_hash = hex::decode(hashed_password).map_err(|error| {
        tracing::error!(error = %error, "invalid stored password hash");
        ApiError::internal("invalid stored password hash")
    })?;

    let mut output = [0_u8; 32];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt.as_str().as_bytes(), &mut output)
        .map_err(|error| {
            tracing::error!(error = %error, "failed to verify password");
            ApiError::internal("failed to verify password")
        })?;

    if stored_hash.len() != output.len() {
        return Ok(false);
    }

    Ok(output.as_slice().ct_eq(stored_hash.as_slice()).into())
}

pub fn create_access_token(user: &User, secret: &str) -> Result<String, ApiError> {
    let now = unix_timestamp() as usize;
    let claims = Claims {
        sub: user.email.clone(),
        role: user.role.clone(),
        iat: now,
        exp: now + TOKEN_TTL_SECONDS,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|error| {
        tracing::error!(error = %error, "failed to encode access token");
        ApiError::internal("failed to create access token")
    })
}

fn decode_access_token(token: &str, secret: &str) -> Result<Claims, ApiError> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    )
    .map_err(|_| ApiError::unauthorized("invalid or expired access token"))?;

    Ok(token_data.claims)
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AuthUser>()
            .cloned()
            .ok_or_else(|| ApiError::unauthorized("authentication required"))
    }
}

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        require_admin(&user)?;
        Ok(Self(user))
    }
}

async fn authenticate_request(
    state: &AppState,
    request: &mut Request,
) -> Result<AuthUser, ApiError> {
    let token = {
        let header_value = request
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| ApiError::unauthorized("missing Authorization header"))?;

        header_value
            .strip_prefix("Bearer ")
            .or_else(|| header_value.strip_prefix("bearer "))
            .ok_or_else(|| ApiError::unauthorized("expected a Bearer token"))?
            .to_string()
    };

    let claims = decode_access_token(&token, state.jwt_secret.expose_secret())?;
    let cache_key = auth_cache_key(&claims.sub);

    let cached_user = match &state.cache {
        Some(cache) => cache
            .get(&cache_key)
            .await
            .and_then(|value| serde_json::from_str::<AuthUser>(&value).ok()),
        None => None,
    };

    let (auth_user, cache_hit) = match cached_user {
        Some(user) => (user, true),
        None => {
            let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = ?")
                .bind(&claims.sub)
                .fetch_optional(&state.pool)
                .await?
                .ok_or_else(|| ApiError::unauthorized("user no longer exists"))?;

            let auth_user = AuthUser {
                id: user.id,
                email: user.email,
                role: user.role,
            };

            if let Some(cache) = &state.cache {
                match serde_json::to_string(&auth_user) {
                    Ok(value) => {
                        cache
                            .set_ex(&cache_key, &value, AUTH_CACHE_TTL_SECONDS)
                            .await
                    }
                    Err(error) => {
                        tracing::warn!(error = %error, "failed to serialize cached user");
                    }
                }
            }

            (auth_user, false)
        }
    };

    tracing::debug!(user_email = %auth_user.email, role = %auth_user.role, cache_hit, "authenticated request");

    request.extensions_mut().insert(CacheHit(cache_hit));
    request.extensions_mut().insert(auth_user.clone());

    Ok(auth_user)
}

#[tracing::instrument(
    name = "auth_middleware",
    skip(state, request, next),
    fields(method = %request.method(), path = %request.uri().path())
)]
pub async fn auth_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    authenticate_request(&state, &mut request).await?;
    Ok(next.run(request).await)
}

pub fn require_admin(user: &AuthUser) -> Result<(), ApiError> {
    if user.is_admin() {
        Ok(())
    } else {
        Err(ApiError::forbidden("admin access required"))
    }
}

pub fn unix_timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before the Unix epoch")
        .as_secs() as i64
}
