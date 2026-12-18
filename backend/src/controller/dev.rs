use crate::{
    AppState,
    error::{ApiError, ErrorResponse},
    models::EmailLog,
};
use axum::{Json, extract::State};

#[utoipa::path(
    get,
    path = "/dev/email-logs/latest",
    tag = "Development",
    responses(
        (status = 200, description = "Latest simulated email", body = EmailLog),
        (status = 404, description = "No emails sent yet", body = ErrorResponse)
    )
)]
#[tracing::instrument(name = "latest_email_log", skip(state))]
pub async fn latest_email_log(State(state): State<AppState>) -> Result<Json<EmailLog>, ApiError> {
    let email = sqlx::query_as::<_, EmailLog>(
        r#"
        SELECT id, to_email, subject, body, code, created_at
        FROM email_logs
        ORDER BY id DESC
        LIMIT 1
        "#,
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::not_found("no emails have been sent yet"))?;

    Ok(Json(email))
}
