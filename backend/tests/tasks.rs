//! Task endpoint authorization and data-isolation tests.

mod common;

use assignment::models::{ADMIN_EMAIL, STAFF_EMAIL};
use common::fixtures::{TestContext, ctx};
use reqwest::StatusCode;
use rstest::rstest;
use serde_json::Value;

/// 1. Staff must not be able to create tasks.
#[rstest]
#[tokio::test]
#[awt]
async fn staff_cannot_create_tasks(#[future] ctx: TestContext) {
    let response = ctx.app.create_task(&ctx.staff_token, "staff task").await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let body: Value = response
        .json()
        .await
        .expect("error response was not valid JSON");
    assert_eq!(body["error"], "admin access required");
}

/// 2. Staff must not be able to assign tasks.
#[rstest]
#[tokio::test]
#[awt]
async fn staff_cannot_assign_tasks(#[future] ctx: TestContext) {
    let task_id = ctx
        .app
        .create_task_ok(&ctx.admin_token, "assignable task")
        .await;

    let response = ctx
        .app
        .assign_tasks(&ctx.staff_token, &[task_id], None)
        .await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

/// 3. Admin can create tasks.
#[rstest]
#[tokio::test]
#[awt]
async fn admin_can_create_tasks(#[future] ctx: TestContext) {
    let response = ctx
        .app
        .create_task(&ctx.admin_token, "write the report")
        .await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = response
        .json()
        .await
        .expect("create task response was not valid JSON");

    assert_eq!(body["title"], "write the report");
    assert_eq!(body["status"], "todo");
    assert_eq!(body["priority"], "medium");
    assert_eq!(body["created_by"], ADMIN_EMAIL);
    assert!(
        body["id"].as_str().is_some_and(|id| !id.is_empty()),
        "created task has no id"
    );
}

/// 4. Admin can assign tasks.
#[rstest]
#[tokio::test]
#[awt]
async fn admin_can_assign_tasks(#[future] ctx: TestContext) {
    let task_ids = vec![
        ctx.app.create_task_ok(&ctx.admin_token, "task a").await,
        ctx.app.create_task_ok(&ctx.admin_token, "task b").await,
    ];

    let response = ctx
        .app
        .assign_tasks(&ctx.admin_token, &task_ids, Some(STAFF_EMAIL))
        .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response
        .json()
        .await
        .expect("assign tasks response was not valid JSON");

    let assigned = body["assigned"]
        .as_array()
        .expect("assigned is not an array");
    assert_eq!(assigned.len(), task_ids.len());
    for task in assigned {
        assert_eq!(task["assigned_to"], STAFF_EMAIL);
        let id = task["id"].as_str().expect("assigned task has no id");
        assert!(
            task_ids.iter().any(|task_id| task_id == id),
            "unexpected assigned task {id}"
        );
    }
}

/// 5. Staff must only see tasks assigned to them (data isolation).
#[rstest]
#[tokio::test]
#[awt]
async fn staff_only_sees_tasks_assigned_to_them(#[future] ctx: TestContext) {
    let assigned_a = ctx.app.create_task_ok(&ctx.admin_token, "assigned a").await;
    let assigned_b = ctx.app.create_task_ok(&ctx.admin_token, "assigned b").await;
    let unassigned = ctx
        .app
        .create_task_ok(&ctx.admin_token, "never assigned")
        .await;

    ctx.app
        .assign_tasks_ok(
            &ctx.admin_token,
            &[assigned_a.clone(), assigned_b.clone()],
            None,
        )
        .await;

    let response = ctx.app.my_tasks(&ctx.staff_token).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response
        .json()
        .await
        .expect("view-my-tasks response was not valid JSON");

    assert_eq!(body["user"]["email"], STAFF_EMAIL);
    assert_eq!(body["user"]["role"], "staff");
    assert_eq!(body["summary"]["total_assigned_tasks"].as_u64(), Some(2));

    let tasks = body["tasks"].as_array().expect("tasks is not an array");
    let ids: Vec<&str> = tasks
        .iter()
        .map(|task| task["id"].as_str().expect("task has no id"))
        .collect();

    assert_eq!(ids.len(), 2);
    assert!(ids.contains(&assigned_a.as_str()));
    assert!(ids.contains(&assigned_b.as_str()));
    assert!(!ids.contains(&unassigned.as_str()));

    // The admin created those tasks but has none assigned to themselves.
    let admin_response = ctx.app.my_tasks(&ctx.admin_token).await;
    assert_eq!(admin_response.status(), StatusCode::OK);
    let admin_body: Value = admin_response
        .json()
        .await
        .expect("admin view-my-tasks response was not valid JSON");
    assert_eq!(
        admin_body["summary"]["total_assigned_tasks"].as_u64(),
        Some(0)
    );
}
