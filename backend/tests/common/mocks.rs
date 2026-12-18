//! `wiremock` helpers for stubbing outbound HTTP dependencies.
//!
//! The app has no outbound HTTP calls yet; when it grows one (email sender,
//! cache, ...), point its base URL at [`start_mock_server`]'s `uri()`.

pub use wiremock::matchers;
pub use wiremock::{Mock, MockServer, ResponseTemplate};

/// Starts an isolated mock server for the current test.
pub async fn start_mock_server() -> MockServer {
    MockServer::start().await
}

/// Convenience responder for a JSON `200 OK`.
pub fn json_ok(body: serde_json::Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

/// Registers a mock answering `{method} {path}` with `body` as JSON.
pub async fn expect_json(server: &MockServer, method: &str, path: &str, body: serde_json::Value) {
    Mock::given(matchers::method(method))
        .and(matchers::path(path))
        .respond_with(json_ok(body))
        .mount(server)
        .await;
}
