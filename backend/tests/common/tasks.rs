//! Request helpers for the task endpoints.

use reqwest::{Response, StatusCode};
use serde_json::{Value, json};

use super::app::TestApp;

impl TestApp {
    /// `POST /tasks` with the given bearer token, returning the raw response.
    pub async fn create_task(&self, token: &str, title: &str) -> Response {
        self.client
            .post(self.url("/tasks"))
            .bearer_auth(token)
            .json(&json!({ "title": title }))
            .send()
            .await
            .expect("create task request failed")
    }

    /// `POST /tasks` expecting `201 Created`; returns the new task id.
    pub async fn create_task_ok(&self, token: &str, title: &str) -> String {
        let response = self.create_task(token, title).await;
        let status = response.status();

        if status != StatusCode::CREATED {
            let body = response.text().await.unwrap_or_default();
            panic!("expected 201 Created when creating task {title:?}, got {status}: {body}");
        }

        let body: Value = response
            .json()
            .await
            .expect("create task response was not valid JSON");
        body["id"]
            .as_str()
            .expect("created task has no id")
            .to_string()
    }

    /// `POST /tasks/assign` with the given bearer token, returning the raw response.
    pub async fn assign_tasks(
        &self,
        token: &str,
        task_ids: &[String],
        assigned_to: Option<&str>,
    ) -> Response {
        self.client
            .post(self.url("/tasks/assign"))
            .bearer_auth(token)
            .json(&json!({ "task_ids": task_ids, "assigned_to": assigned_to }))
            .send()
            .await
            .expect("assign tasks request failed")
    }

    /// `POST /tasks/assign` expecting `200 OK`; returns the response body.
    pub async fn assign_tasks_ok(
        &self,
        token: &str,
        task_ids: &[String],
        assigned_to: Option<&str>,
    ) -> Value {
        let response = self.assign_tasks(token, task_ids, assigned_to).await;
        let status = response.status();

        if status != StatusCode::OK {
            let body = response.text().await.unwrap_or_default();
            panic!("expected 200 OK when assigning tasks, got {status}: {body}");
        }

        response
            .json()
            .await
            .expect("assign tasks response was not valid JSON")
    }

    /// `GET /tasks/view-my-tasks` with the given bearer token.
    pub async fn my_tasks(&self, token: &str) -> Response {
        self.client
            .get(self.url("/tasks/view-my-tasks"))
            .bearer_auth(token)
            .send()
            .await
            .expect("view-my-tasks request failed")
    }
}
