use crate::{
    AppState,
    auth::{AdminUser, AuthUser, CacheHit, unix_timestamp},
    error::{ApiError, ErrorResponse},
    models::{
        AssignTasksRequest, AssignTasksResponse, CacheMeta, CreateTaskRequest, MyTask,
        MyTasksResponse, STAFF_EMAIL, TASK_PRIORITIES, TASK_STATUSES, TaskSummary, TaskWithUsers,
        User, UserSummary,
    },
};
use axum::{Extension, Json, extract::State, http::StatusCode};
use uuid::Uuid;

const TASK_BY_ID: &str = r#"
SELECT
    t.id,
    t.title,
    t.description,
    t.status,
    t.priority,
    t.created_by_id,
    t.assigned_to_id,
    creator.email AS created_by,
    assignee.email AS assigned_to,
    t.created_at,
    t.updated_at
FROM tasks t
JOIN users creator ON creator.id = t.created_by_id
LEFT JOIN users assignee ON assignee.id = t.assigned_to_id
WHERE t.id = ?
"#;

#[utoipa::path(
    post,
    path = "/tasks",
    tag = "Tasks",
    security(("bearer_auth" = [])),
    request_body = CreateTaskRequest,
    responses(
        (status = 201, description = "Task created", body = TaskWithUsers),
        (status = 400, description = "Invalid task", body = ErrorResponse),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse),
        (status = 403, description = "Admin access required", body = ErrorResponse)
    )
)]
#[tracing::instrument(
    name = "create_task",
    skip(state, auth_user, payload),
    fields(user_email = %auth_user.email)
)]
pub async fn create_task(
    State(state): State<AppState>,
    AdminUser(auth_user): AdminUser,
    Json(payload): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskWithUsers>), ApiError> {
    let title = payload.title.trim();
    if title.is_empty() {
        return Err(ApiError::bad_request("title must not be empty"));
    }

    let status = payload.status.unwrap_or_else(|| "todo".to_string());
    let status = status.trim().to_lowercase();
    if !TASK_STATUSES.contains(&status.as_str()) {
        return Err(ApiError::bad_request(format!(
            "status must be one of: {}",
            TASK_STATUSES.join(", ")
        )));
    }

    let priority = payload
        .priority
        .unwrap_or_else(|| "medium".to_string())
        .trim()
        .to_lowercase();
    if !TASK_PRIORITIES.contains(&priority.as_str()) {
        return Err(ApiError::bad_request(format!(
            "priority must be one of: {}",
            TASK_PRIORITIES.join(", ")
        )));
    }

    let now = unix_timestamp();
    let task_id = Uuid::new_v4().to_string();

    sqlx::query(
        r#"
        INSERT INTO tasks (
            id, title, description, status, priority,
            created_by_id, assigned_to_id, created_at, updated_at
        )
        VALUES (?, ?, ?, ?, ?, ?, NULL, ?, ?)
        "#,
    )
    .bind(&task_id)
    .bind(title)
    .bind(payload.description.trim())
    .bind(&status)
    .bind(&priority)
    .bind(&auth_user.id)
    .bind(now)
    .bind(now)
    .execute(&state.pool)
    .await?;

    let task = fetch_task(&state, &task_id).await?;
    tracing::debug!(task_id = %task_id, "task created");

    Ok((StatusCode::CREATED, Json(task)))
}

#[utoipa::path(
    post,
    path = "/tasks/assign",
    tag = "Tasks",
    security(("bearer_auth" = [])),
    request_body = AssignTasksRequest,
    responses(
        (status = 200, description = "Tasks assigned", body = AssignTasksResponse),
        (status = 400, description = "Invalid assignment", body = ErrorResponse),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse),
        (status = 403, description = "Admin access required", body = ErrorResponse),
        (status = 404, description = "Task or assignee not found", body = ErrorResponse)
    )
)]
#[tracing::instrument(
    name = "assign_tasks",
    skip(state, auth_user, payload),
    fields(user_email = %auth_user.email)
)]
pub async fn assign_tasks(
    State(state): State<AppState>,
    AdminUser(auth_user): AdminUser,
    Json(payload): Json<AssignTasksRequest>,
) -> Result<Json<AssignTasksResponse>, ApiError> {
    let mut task_ids = Vec::new();
    for task_id in payload.task_ids {
        if !task_ids.contains(&task_id) {
            task_ids.push(task_id);
        }
    }

    if task_ids.is_empty() {
        return Err(ApiError::bad_request("task_ids must not be empty"));
    }

    let assignee_email = payload
        .assigned_to
        .unwrap_or_else(|| STAFF_EMAIL.to_string())
        .trim()
        .to_lowercase();

    let assignee = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = ?")
        .bind(&assignee_email)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("assignee not found"))?;

    if assignee.role != "staff" {
        return Err(ApiError::bad_request(
            "tasks can only be assigned to a staff user",
        ));
    }

    tracing::debug!(
        assignee = %assignee_email,
        task_count = task_ids.len(),
        "assigning tasks"
    );

    let now = unix_timestamp();
    let mut transaction = state.pool.begin().await?;

    for task_id in &task_ids {
        let result = sqlx::query(
            r#"
            UPDATE tasks
            SET assigned_to_id = ?, updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(&assignee.id)
        .bind(now)
        .bind(task_id)
        .execute(&mut *transaction)
        .await?;

        if result.rows_affected() != 1 {
            return Err(ApiError::not_found(format!("task {task_id} not found")));
        }
    }

    transaction.commit().await?;

    let mut assigned = Vec::with_capacity(task_ids.len());
    for task_id in task_ids {
        assigned.push(fetch_task(&state, &task_id).await?);
    }

    Ok(Json(AssignTasksResponse { assigned }))
}

#[utoipa::path(
    get,
    path = "/tasks/view-my-tasks",
    tag = "Tasks",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Tasks assigned to the current user", body = MyTasksResponse),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse)
    )
)]
#[tracing::instrument(
    name = "view_my_tasks",
    skip(state, auth_user, cache_hit),
    fields(user_email = %auth_user.email)
)]
pub async fn view_my_tasks(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Extension(cache_hit): Extension<CacheHit>,
) -> Result<Json<MyTasksResponse>, ApiError> {
    let tasks = sqlx::query_as::<_, MyTask>(
        r#"
        SELECT
            t.id,
            t.title,
            t.status,
            t.priority,
            assignee.email AS assigned_to
        FROM tasks t
        JOIN users assignee ON assignee.id = t.assigned_to_id
        WHERE t.assigned_to_id = ?
        ORDER BY
            CASE t.priority
                WHEN 'high' THEN 0
                WHEN 'medium' THEN 1
                WHEN 'low' THEN 2
                ELSE 3
            END,
            t.created_at,
            t.id
        "#,
    )
    .bind(&auth_user.id)
    .fetch_all(&state.pool)
    .await?;

    let total_assigned_tasks = tasks.len();
    tracing::debug!(task_count = total_assigned_tasks, "loaded assigned tasks");

    Ok(Json(MyTasksResponse {
        user: UserSummary {
            email: auth_user.email,
            role: auth_user.role,
        },
        tasks,
        summary: TaskSummary {
            total_assigned_tasks,
        },
        cache: CacheMeta { hit: cache_hit.0 },
    }))
}

async fn fetch_task(state: &AppState, task_id: &str) -> Result<TaskWithUsers, ApiError> {
    sqlx::query_as::<_, TaskWithUsers>(TASK_BY_ID)
        .bind(task_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found(format!("task {task_id} not found")))
}
