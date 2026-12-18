//! `proptest` strategies for domain-shaped input.

use assignment::models::{TASK_PRIORITIES, TASK_STATUSES};
use proptest::prelude::*;
use serde_json::{Value, json};

/// ASCII email matching the API's simple expectations.
pub fn email() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_]{0,15}@example\\.com"
}

pub fn password() -> impl Strategy<Value = String> {
    "[A-Za-z0-9!@#$%^&*]{8,32}"
}

pub fn task_title() -> impl Strategy<Value = String> {
    "[A-Za-z0-9][A-Za-z0-9 ,.:;_-]{0,63}"
}

pub fn task_description() -> impl Strategy<Value = String> {
    "[ -~]{0,200}"
}

/// A valid status, sampled from [`TASK_STATUSES`].
pub fn task_status() -> impl Strategy<Value = String> {
    prop::sample::select(TASK_STATUSES).prop_map(str::to_string)
}

/// A valid priority, sampled from [`TASK_PRIORITIES`].
pub fn task_priority() -> impl Strategy<Value = String> {
    prop::sample::select(TASK_PRIORITIES).prop_map(str::to_string)
}

/// A non-empty string that is guaranteed not to be a valid status.
pub fn invalid_task_status() -> impl Strategy<Value = String> {
    "[a-z]{1,10}".prop_filter("must not be a valid status", |status| {
        !TASK_STATUSES.contains(&status.as_str())
    })
}

/// A UUID-shaped task identifier.
pub fn task_id() -> impl Strategy<Value = String> {
    "[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"
}

pub fn login_payload() -> impl Strategy<Value = Value> {
    (email(), password())
        .prop_map(|(email, password)| json!({ "email": email, "password": password }))
}

pub fn create_task_payload() -> impl Strategy<Value = Value> {
    (
        task_title(),
        task_description(),
        prop::option::of(task_status()),
        prop::option::of(task_priority()),
    )
        .prop_map(|(title, description, status, priority)| {
            json!({
                "title": title,
                "description": description,
                "status": status,
                "priority": priority,
            })
        })
}

pub fn assign_tasks_payload() -> impl Strategy<Value = Value> {
    (
        prop::collection::vec(task_id(), 1..5),
        prop::option::of(email()),
    )
        .prop_map(
            |(task_ids, assigned_to)| json!({ "task_ids": task_ids, "assigned_to": assigned_to }),
        )
}

/// Arbitrary (possibly empty) unicode string, for robustness properties.
pub fn arbitrary_string() -> impl Strategy<Value = String> {
    prop::collection::vec(any::<char>(), 0..24).prop_map(|chars| chars.into_iter().collect())
}

/// Arbitrary non-empty unicode password.
pub fn arbitrary_password() -> impl Strategy<Value = String> {
    prop::collection::vec(any::<char>(), 1..32).prop_map(|chars| chars.into_iter().collect())
}
