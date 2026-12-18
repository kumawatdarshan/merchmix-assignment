//! Helpers for seeding users and obtaining bearer tokens.

use assignment::models::{ADMIN_EMAIL, ADMIN_PASSWORD, STAFF_EMAIL, STAFF_PASSWORD};
use reqwest::Response;
use serde::Deserialize;
use serde_json::{Value, json};

use super::app::TestApp;

#[derive(Debug, Deserialize)]
pub struct LoginBody {
    pub challenge_id: String,
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct EmailLogBody {
    pub code: String,
}

#[derive(Debug, Deserialize)]
pub struct AuthBody {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: usize,
}

impl TestApp {
    /// Calls `POST /seed/users`; idempotent thanks to the upsert in the handler.
    pub async fn seed_users(&self) {
        let response = self
            .client
            .post(self.url("/seed/users"))
            .send()
            .await
            .expect("seed request failed");
        expect_success(response).await;
    }

    /// `POST /auth/login` returning the raw response, for negative tests.
    pub async fn login_raw(&self, email: &str, password: &str) -> Response {
        self.client
            .post(self.url("/auth/login"))
            .json(&json!({ "email": email, "password": password }))
            .send()
            .await
            .expect("login request failed")
    }

    /// Starts the login flow and returns the created 2FA challenge.
    pub async fn login(&self, email: &str, password: &str) -> LoginBody {
        expect_success(self.login_raw(email, password).await)
            .await
            .json::<LoginBody>()
            .await
            .expect("login response was not valid JSON")
    }

    /// Reads the 2FA code from the latest simulated email.
    pub async fn latest_2fa_code(&self) -> String {
        let response = self
            .client
            .get(self.url("/dev/email-logs/latest"))
            .send()
            .await
            .expect("email log request failed");

        expect_success(response)
            .await
            .json::<EmailLogBody>()
            .await
            .expect("email log response was not valid JSON")
            .code
    }

    /// `POST /auth/verify-2fa` with an explicit payload, returning the raw response.
    pub async fn verify_2fa_payload(&self, payload: Value) -> Response {
        self.client
            .post(self.url("/auth/verify-2fa"))
            .json(&payload)
            .send()
            .await
            .expect("2FA verification request failed")
    }

    /// `POST /auth/verify-2fa` with an explicit challenge and code.
    pub async fn verify_2fa_raw(&self, challenge_id: &str, code: &str) -> Response {
        self.verify_2fa_payload(json!({ "challenge_id": challenge_id, "code": code }))
            .await
    }

    /// Completes a challenge using the code from the latest email.
    pub async fn verify_2fa(&self, challenge_id: &str) -> AuthBody {
        let code = self.latest_2fa_code().await;
        expect_success(self.verify_2fa_raw(challenge_id, &code).await)
            .await
            .json::<AuthBody>()
            .await
            .expect("2FA response was not valid JSON")
    }

    /// Full flow: login -> read emailed code -> verify -> access token.
    pub async fn login_token(&self, email: &str, password: &str) -> String {
        let login = self.login(email, password).await;
        self.verify_2fa(&login.challenge_id).await.access_token
    }

    /// Seeds the users and returns an admin bearer token.
    pub async fn admin_token(&self) -> String {
        self.seed_users().await;
        self.login_token(ADMIN_EMAIL, ADMIN_PASSWORD).await
    }

    /// Seeds the users and returns a staff bearer token.
    pub async fn staff_token(&self) -> String {
        self.seed_users().await;
        self.login_token(STAFF_EMAIL, STAFF_PASSWORD).await
    }
}

/// Asserts a successful status and returns the response for further parsing.
async fn expect_success(response: Response) -> Response {
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        panic!("expected a success response, got {status}: {body}");
    }
    response
}
