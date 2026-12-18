use utoipa::{
    Modify, OpenApi,
    openapi::{
        OpenApi as OpenApiSpec,
        security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    },
};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Task API",
        version = "0.1.0",
        description = "Axum task API with JWT authentication and role-based access."
    ),
    paths(
        crate::controller::users::seed_users,
        crate::controller::auth::login,
        crate::controller::auth::verify_two_factor,
        crate::controller::dev::latest_email_log,
        crate::controller::tasks::create_task,
        crate::controller::tasks::assign_tasks,
        crate::controller::tasks::view_my_tasks
    ),
    components(schemas(
        crate::error::ErrorResponse,
        crate::models::EmailLog,
        crate::models::TaskWithUsers,
        crate::models::MyTask,
        crate::models::UserSummary,
        crate::models::TaskSummary,
        crate::models::CacheMeta,
        crate::models::MyTasksResponse,
        crate::models::LoginRequest,
        crate::models::LoginResponse,
        crate::models::VerifyTwoFactorRequest,
        crate::models::AuthResponse,
        crate::models::SeedUser,
        crate::models::SeedUsersResponse,
        crate::models::CreateTaskRequest,
        crate::models::AssignTasksRequest,
        crate::models::AssignTasksResponse
    )),
    tags(
        (name = "Auth", description = "Login and two-factor verification"),
        (name = "Users", description = "Development user seeding"),
        (name = "Tasks", description = "Task creation, assignment, and listing"),
        (name = "Development", description = "Development-only helpers")
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut OpenApiSpec) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}
