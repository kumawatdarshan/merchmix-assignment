use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

pub const ADMIN_EMAIL: &str = "admin@example.com";
pub const ADMIN_PASSWORD: &str = "Admin123!";
pub const ADMIN_NAME: &str = "Admin";

pub const STAFF_EMAIL: &str = "jamesbond@example.com";
pub const STAFF_PASSWORD: &str = "Bond123!";
pub const STAFF_NAME: &str = "James Bond";

pub const TASK_STATUSES: &[&str] = &["todo", "in_progress", "done"];
pub const TASK_PRIORITIES: &[&str] = &["low", "medium", "high"];

#[derive(Clone, Debug, FromRow)]
pub struct User {
    pub id: String,
    pub full_name: String,
    pub email: String,
    pub hashed_password: String,
    pub salt: String,
    pub role: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, FromRow)]
pub struct TwoFactorChallenge {
    pub id: String,
    pub user_id: String,
    pub code: String,
    pub expires_at: i64,
    pub consumed: i64,
}

#[derive(Debug, FromRow, Serialize, ToSchema)]
pub struct EmailLog {
    pub id: i64,
    pub to_email: String,
    pub subject: String,
    pub body: String,
    pub code: String,
    pub created_at: i64,
}

#[derive(Debug, FromRow, Serialize, ToSchema)]
pub struct TaskWithUsers {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub priority: String,
    pub created_by_id: String,
    pub assigned_to_id: Option<String>,
    pub created_by: String,
    pub assigned_to: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, FromRow, Serialize, ToSchema)]
pub struct MyTask {
    pub id: String,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub assigned_to: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserSummary {
    pub email: String,
    pub role: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TaskSummary {
    pub total_assigned_tasks: usize,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CacheMeta {
    pub hit: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MyTasksResponse {
    pub user: UserSummary,
    pub tasks: Vec<MyTask>,
    pub summary: TaskSummary,
    pub cache: CacheMeta,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    #[schema(value_type = String)]
    pub password: SecretString,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LoginResponse {
    pub challenge_id: String,
    pub email: String,
    pub expires_in: i64,
    pub message: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VerifyTwoFactorRequest {
    pub challenge_id: Option<String>,
    pub email: Option<String>,
    #[schema(value_type = String)]
    pub code: SecretString,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    pub access_token: String,
    #[schema(value_type = String, example = "Bearer")]
    pub token_type: &'static str,
    pub expires_in: usize,
    pub user: UserSummary,
}

#[derive(Debug, FromRow, Serialize, ToSchema)]
pub struct SeedUser {
    pub id: String,
    pub full_name: String,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SeedUsersResponse {
    pub users: Vec<SeedUser>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTaskRequest {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub status: Option<String>,
    pub priority: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssignTasksRequest {
    pub task_ids: Vec<String>,
    pub assigned_to: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AssignTasksResponse {
    pub assigned: Vec<TaskWithUsers>,
}
