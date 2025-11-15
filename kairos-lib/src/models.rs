use std::{collections::HashMap, fmt::Display};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub struct User {
    #[serde(rename = "userId")]
    pub user_id: Uuid,
    pub name: String,
    pub email: String,
    #[serde(rename = "oauthProvider")]
    pub oauth_provider: Option<OauthProvider>,
    pub picture: Option<String>,
    pub u_type: UserPlan,
}

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub enum OauthProvider {
    #[allow(non_camel_case_types)]
    google,
    #[allow(non_camel_case_types)]
    github,
}

impl Display for OauthProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub enum UserPlan {
    #[allow(non_camel_case_types)]
    free,
    #[allow(non_camel_case_types)]
    pro,
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
pub struct Project {
    #[serde(rename = "projectId")]
    pub project_id: Uuid,
    #[serde(rename = "userId")]
    pub user_id: Uuid,
    #[serde(rename = "projectName")]
    pub project_name: String,
    pub colour: String,
    pub deadline: Option<DateTime<Utc>>,
    pub priority: Option<i32>,
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
pub struct Session {
    #[serde(rename = "sessionId")]
    pub session_id: Uuid,
    #[serde(rename = "userId")]
    pub user_id: Uuid,
    #[serde(rename = "projectId")]
    pub project_id: Uuid,
    #[serde(rename = "startedAt")]
    pub started_at: DateTime<Utc>,
    #[serde(rename = "endedAt")]
    pub ended_at: Option<DateTime<Utc>>,
    pub duration: i32,
}

#[derive(Debug, PartialEq, Hash, Eq)]
pub enum ExternalApi {
    Todoist,
    GCalendar,
}

impl Display for ExternalApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExternalApi::Todoist => f.write_str("todoist"),
            ExternalApi::GCalendar => f.write_str("gcal"),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Task {
    pub id: String,
    pub assigner_id: Option<String>,
    pub assignee_id: Option<String>,
    pub project_id: String,
    pub section_id: Option<String>,
    pub parent_id: Option<String>,
    pub order: i32,
    pub content: String,
    pub description: String,
    pub is_completed: bool,
    pub labels: Vec<String>,
    pub priority: i32,
    pub comment_count: i32,
    pub creator_id: String,
    pub created_at: String,
    pub due: Option<Due>,
    pub url: String,
    pub duration: Option<String>,
    pub deadline: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Due {
    pub date: String,
    pub string: String,
    pub lang: String,
    pub is_recurring: bool,
}
