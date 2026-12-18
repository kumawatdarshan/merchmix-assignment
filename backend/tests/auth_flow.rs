//! Stored password hashes and the full authentication cycle.

mod common;

use assignment::auth::{unix_timestamp, verify_password};
use assignment::models::{ADMIN_EMAIL, ADMIN_PASSWORD, STAFF_EMAIL, STAFF_PASSWORD};
use common::app::{TEST_JWT_SECRET, TestApp, spawn_app};
use common::auth::AuthBody;
use common::fixtures::{TestContext, app, ctx};
use common::strategies::arbitrary_string;
use proptest::prelude::*;
use reqwest::{StatusCode, header};
use rstest::rstest;
use serde_json::{Value, json};
use sqlx::SqlitePool;

const WRONG_PASSWORD: &str = "definitely-not-the-password";
const UNKNOWN_EMAIL: &str = "nobody@example.com";

async fn stored_credentials(pool: &SqlitePool, email: &str) -> (String, String) {
    sqlx::query_as("SELECT hashed_password, salt FROM users WHERE email = ?")
        .bind(email)
        .fetch_one(pool)
        .await
        .expect("failed to read the stored password credentials")
}

/// Signs a token with the same claim shape the API issues.
fn signed_token(secret: &str, exp: usize) -> String {
    #[derive(serde::Serialize)]
    struct Claims {
        sub: &'static str,
        role: &'static str,
        iat: usize,
        exp: usize,
    }

    jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &Claims {
            sub: ADMIN_EMAIL,
            role: "admin",
            iat: 0,
            exp,
        },
        &jsonwebtoken::EncodingKey::from_secret(secret.as_bytes()),
    )
    .expect("failed to sign the token")
}

#[rstest]
#[case::admin(ADMIN_EMAIL, ADMIN_PASSWORD)]
#[case::staff(STAFF_EMAIL, STAFF_PASSWORD)]
#[tokio::test]
#[awt]
async fn seeded_password_is_stored_hashed(
    #[future] ctx: TestContext,
    #[case] email: &str,
    #[case] password: &str,
) {
    let (stored, salt) = stored_credentials(&ctx.app.pool, email).await;

    assert_ne!(stored, password, "the plaintext password was stored");
    assert!(!stored.contains(password));
    assert_eq!(stored.len(), 64, "expected a 32-byte hex digest");
    assert!(stored.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(!salt.is_empty(), "the salt was not stored");
    assert!(
        verify_password(password, &stored, &salt).expect("verification failed"),
        "the stored credentials do not verify the plaintext password"
    );
}

#[rstest]
#[tokio::test]
#[awt]
async fn reseeding_rotates_the_salt(#[future] ctx: TestContext) {
    let (before_hash, before_salt) = stored_credentials(&ctx.app.pool, ADMIN_EMAIL).await;

    ctx.app.seed_users().await;

    let (after_hash, after_salt) = stored_credentials(&ctx.app.pool, ADMIN_EMAIL).await;

    assert_ne!(
        before_salt, after_salt,
        "re-seeding must generate a fresh salt"
    );
    assert_ne!(before_hash, after_hash);
    assert!(
        verify_password(ADMIN_PASSWORD, &before_hash, &before_salt).expect("verification failed")
    );
    assert!(
        verify_password(ADMIN_PASSWORD, &after_hash, &after_salt).expect("verification failed")
    );
}

#[rstest]
#[tokio::test]
#[awt]
async fn login_creates_a_pending_challenge(#[future] ctx: TestContext) {
    let login = ctx.app.login(ADMIN_EMAIL, ADMIN_PASSWORD).await;

    let (code, consumed, expires_at): (String, i64, i64) =
        sqlx::query_as("SELECT code, consumed, expires_at FROM two_factor_challenges WHERE id = ?")
            .bind(&login.challenge_id)
            .fetch_one(&ctx.app.pool)
            .await
            .expect("challenge row was not created");

    assert_eq!(consumed, 0);
    assert!(
        expires_at > unix_timestamp(),
        "challenge is already expired"
    );
    assert_eq!(code, ctx.app.latest_2fa_code().await);
}

#[rstest]
#[case::wrong_password(ADMIN_EMAIL, WRONG_PASSWORD, StatusCode::UNAUTHORIZED)]
#[case::unknown_email(UNKNOWN_EMAIL, ADMIN_PASSWORD, StatusCode::UNAUTHORIZED)]
#[case::empty_email("", ADMIN_PASSWORD, StatusCode::BAD_REQUEST)]
#[case::empty_password(ADMIN_EMAIL, "", StatusCode::BAD_REQUEST)]
#[tokio::test]
#[awt]
async fn login_rejects_invalid_credentials(
    #[future] ctx: TestContext,
    #[case] email: &str,
    #[case] password: &str,
    #[case] expected: StatusCode,
) {
    let response = ctx.app.login_raw(email, password).await;

    assert_eq!(response.status(), expected);
}

#[rstest]
#[tokio::test]
#[awt]
async fn login_does_not_reveal_whether_the_email_exists(#[future] ctx: TestContext) {
    let wrong_password = ctx.app.login_raw(ADMIN_EMAIL, WRONG_PASSWORD).await;
    let unknown_email = ctx.app.login_raw(UNKNOWN_EMAIL, WRONG_PASSWORD).await;

    assert_eq!(wrong_password.status(), unknown_email.status());

    let wrong_body: Value = wrong_password.json().await.expect("invalid JSON");
    let unknown_body: Value = unknown_email.json().await.expect("invalid JSON");
    assert_eq!(wrong_body["error"], unknown_body["error"]);
}

#[rstest]
#[tokio::test]
#[awt]
async fn login_email_is_case_insensitive(#[future] ctx: TestContext) {
    let response = ctx.app.login_raw("ADMIN@Example.COM", ADMIN_PASSWORD).await;

    assert_eq!(response.status(), StatusCode::OK);
}

#[rstest]
#[tokio::test]
#[awt]
async fn verify_2fa_rejects_a_wrong_code(#[future] ctx: TestContext) {
    let login = ctx.app.login(ADMIN_EMAIL, ADMIN_PASSWORD).await;
    let real_code = ctx.app.latest_2fa_code().await;
    let wrong_code = if real_code == "000000" {
        "000001"
    } else {
        "000000"
    };

    let response = ctx
        .app
        .verify_2fa_raw(&login.challenge_id, wrong_code)
        .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[rstest]
#[tokio::test]
#[awt]
async fn challenge_is_single_use(#[future] ctx: TestContext) {
    let login = ctx.app.login(ADMIN_EMAIL, ADMIN_PASSWORD).await;
    let auth = ctx.app.verify_2fa(&login.challenge_id).await;
    assert!(!auth.access_token.is_empty());

    let code = ctx.app.latest_2fa_code().await;
    let second_attempt = ctx.app.verify_2fa_raw(&login.challenge_id, &code).await;

    assert_eq!(second_attempt.status(), StatusCode::UNAUTHORIZED);
}

#[rstest]
#[tokio::test]
#[awt]
async fn expired_challenge_is_rejected(#[future] ctx: TestContext) {
    let login = ctx.app.login(ADMIN_EMAIL, ADMIN_PASSWORD).await;

    sqlx::query("UPDATE two_factor_challenges SET expires_at = 0 WHERE id = ?")
        .bind(&login.challenge_id)
        .execute(&ctx.app.pool)
        .await
        .expect("failed to expire the challenge");

    let code = ctx.app.latest_2fa_code().await;
    let response = ctx.app.verify_2fa_raw(&login.challenge_id, &code).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[rstest]
#[tokio::test]
#[awt]
async fn verify_2fa_accepts_an_email_instead_of_a_challenge_id(#[future] ctx: TestContext) {
    ctx.app.login(ADMIN_EMAIL, ADMIN_PASSWORD).await;
    let code = ctx.app.latest_2fa_code().await;

    let response = ctx
        .app
        .verify_2fa_payload(json!({ "email": ADMIN_EMAIL, "code": code }))
        .await;

    assert_eq!(response.status(), StatusCode::OK);
}

#[rstest]
#[tokio::test]
#[awt]
async fn full_auth_cycle_grants_access(#[future] app: TestApp) {
    app.seed_users().await;
    let login = app.login(ADMIN_EMAIL, ADMIN_PASSWORD).await;
    let code = app.latest_2fa_code().await;

    let verify = app.verify_2fa_raw(&login.challenge_id, &code).await;
    assert_eq!(verify.status(), StatusCode::OK);
    let auth: AuthBody = verify
        .json()
        .await
        .expect("2FA response was not valid JSON");
    assert_eq!(auth.token_type, "Bearer");
    assert!(!auth.access_token.is_empty());

    let me = app.my_tasks(&auth.access_token).await;
    assert_eq!(me.status(), StatusCode::OK);
    let body: Value = me
        .json()
        .await
        .expect("view-my-tasks response was not valid JSON");
    assert_eq!(body["user"]["email"], ADMIN_EMAIL);

    // The raw token is only accepted behind the Bearer scheme.
    let bare = app
        .client
        .get(app.url("/tasks/view-my-tasks"))
        .header(header::AUTHORIZATION, &auth.access_token)
        .send()
        .await
        .expect("request failed");
    assert_eq!(bare.status(), StatusCode::UNAUTHORIZED);
}

#[rstest]
#[case::garbage("garbage")]
#[case::missing_scheme("just-a-token")]
#[case::empty_bearer("Bearer ")]
#[tokio::test]
#[awt]
async fn malformed_authorization_is_rejected(
    #[future] ctx: TestContext,
    #[case] header_value: &str,
) {
    let response = ctx
        .app
        .client
        .get(ctx.app.url("/tasks/view-my-tasks"))
        .header(header::AUTHORIZATION, header_value)
        .send()
        .await
        .expect("request failed");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[rstest]
#[tokio::test]
#[awt]
async fn expired_token_is_rejected(#[future] ctx: TestContext) {
    let token = signed_token(TEST_JWT_SECRET, 1);

    let response = ctx
        .app
        .client
        .get(ctx.app.url("/tasks/view-my-tasks"))
        .bearer_auth(token)
        .send()
        .await
        .expect("request failed");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[rstest]
#[tokio::test]
#[awt]
async fn token_signed_with_another_secret_is_rejected(#[future] ctx: TestContext) {
    let token = signed_token("not-the-test-secret", unix_timestamp() as usize + 3600);

    let response = ctx
        .app
        .client
        .get(ctx.app.url("/tasks/view-my-tasks"))
        .bearer_auth(token)
        .send()
        .await
        .expect("request failed");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(8))]

    /// Arbitrary credentials must never produce a server error.
    #[test]
    fn login_never_returns_a_server_error(
        email in arbitrary_string(),
        password in arbitrary_string(),
    ) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("failed to build a runtime");

        let status = runtime.block_on(async {
            let app = spawn_app().await;
            app.login_raw(&email, &password).await.status()
        });

        prop_assert!(
            !status.is_server_error(),
            "login returned {status} for email {email:?}"
        );
    }
}
