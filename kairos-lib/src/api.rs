use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::{
    error::Error,
    models::{Project, Session, User},
    OauthProvider, OauthUser, Task,
};

#[derive(Debug)]
pub struct ApiClient {
    client: Client,
    server_url: String,
    user_id: Option<Uuid>,
    access_token: Option<String>,
    refresh_token: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct LoginResponse {
    pub user: User,
    pub access_token: String,
    pub refresh_token: String,
}

const TODOIST_API: &str = "https://api.todoist.com/rest/v2";
const TODOIST_TAG: &str = "Current";

impl ApiClient {
    pub fn new(server_url: &str) -> Self {
        Self {
            client: Client::new(),
            server_url: server_url.to_string(),
            user_id: None,
            access_token: None,
            refresh_token: None,
        }
    }

    // pub async fn set_user_id(&mut self, user_id: &str) -> Result<(), Error> {
    //     if user_id.is_empty() {
    //         return Err(Error::InternalError("Invalid user id".to_string()));
    //     }
    //     self.user_id = Some(user_id.to_string());
    //     Ok(())
    // }

    pub async fn login_user(&mut self, oauth_user: &OauthUser) -> Result<User, Error> {
        println!("calling login");
        let url = format!("{}/login/{}", self.server_url, OauthProvider::google);
        let response = self
            .client
            .post(url.clone())
            .json(oauth_user)
            .send()
            .await?;
        //TODO: this will give the tokens, store it in keyring

        if response.status().is_success() {
            let res: LoginResponse = response.json().await?;
            self.user_id = Some(res.user.user_id);
            self.access_token = Some(res.access_token);
            self.refresh_token = Some(res.refresh_token);
            Ok(res.user)
        } else {
            let status = response.status();
            let reason = response
                .text()
                .await
                .unwrap_or_else(|_| "<failed to read body>".to_string());

            match status {
                StatusCode::UNAUTHORIZED => Err(Error::InvalidToken),
                _ => Err(Error::InternalError(format!("HTTP {}: {}", status, reason))),
            }
        }
    }

    pub async fn get_projects(&self) -> Result<Vec<Project>, Error> {
        let user_id = self.user_id.as_ref().ok_or(Error::NotLoggedIn)?;
        let access_token = self
            .access_token
            .as_ref()
            .ok_or(Error::NotLoggedIn)?
            .to_owned();
        let response = self
            .client
            .get(format!("{}/get_projects/{}", self.server_url, user_id))
            .bearer_auth(access_token)
            .send()
            .await?;
        let r = response.json().await?;
        Ok(r)
    }

    pub async fn get_sessions(&self) -> Result<Vec<Session>, Error> {
        let user_id = self.user_id.as_ref().ok_or(Error::NotLoggedIn)?;
        let access_token = self
            .access_token
            .as_ref()
            .ok_or(Error::NotLoggedIn)?
            .to_owned();
        let response = self
            .client
            .get(format!("{}/get_sessions/{}", self.server_url, user_id))
            .bearer_auth(access_token)
            .send()
            .await?;

        Ok(response.json().await?)
    }

    pub async fn get_active_session(&self) -> Result<Session, Error> {
        let user_id = self.user_id.as_ref().ok_or(Error::NotLoggedIn)?;
        let response = self
            .client
            .get(format!(
                "{}/check_active_session/{}",
                self.server_url, user_id
            ))
            .send()
            .await?;

        Ok(response.json().await?)
    }

    pub async fn get_today_total(&self) -> Result<u32, Error> {
        let user_id = self.user_id.as_ref().ok_or(Error::NotLoggedIn)?;
        let response = self
            .client
            .get(format!(
                "{}/get_todays_focus_time/{}",
                self.server_url, user_id
            ))
            .send()
            .await?;

        Ok(response.json().await?)
    }

    pub async fn get_current_task(&self, todoist_secret: &String) -> Result<Task, Error> {
        let response = self
            .client
            .get(format!("{}/tasks?label={}", TODOIST_API, TODOIST_TAG))
            .header("Authorization", format!("Bearer {}", todoist_secret))
            .send()
            .await?;
        let res: Vec<Task> = response.json().await?;

        if let Some(task) = res.first().cloned() {
            Ok(task)
        } else {
            Err(Error::NoTasksFound)
        }
    }

    pub async fn add_project(&self, project: &Project) -> Result<(), Error> {
        let user_id = self.user_id.as_ref().ok_or(Error::NotLoggedIn)?;

        let req_body = json!({
          "projectId": uuid::Uuid::new_v4(),
          "userId": user_id,
          "projectName": project.project_name,
          "colour": project.colour
        });

        let _response = self
            .client
            .post(format!("{}/add_project", self.server_url))
            .json(&req_body)
            .send()
            .await?;
        Ok(())
    }

    pub async fn add_session(&self, project_id: &Uuid, session: &Session) -> Result<(), Error> {
        let user_id = self.user_id.as_ref().ok_or(Error::NotLoggedIn)?;

        let req_body = json!({
          "sessionId": session.session_id,
          "projectId": project_id,
          "userId": user_id,
          "startedAt": chrono::Utc::now(),
          "endedAt": null,
          "duration": 0
        }
        );
        let _response = self
            .client
            .post(format!("{}/add_session", self.server_url))
            .json(&req_body)
            .send()
            .await?;
        Ok(())
    }
    pub async fn update_session(&self, project_id: &Uuid, session: &Session) -> Result<(), Error> {
        let user_id = self.user_id.as_ref().ok_or(Error::NotLoggedIn)?;

        let req_body = json!({
          "sessionId": session.session_id,
          "projectId": project_id,
          "userId": user_id,
          "startedAt": session.started_at,
          "endedAt": session.ended_at,
          "duration": session.duration
        }
        );
        let _response = self
            .client
            .post(format!("{}/update_session", self.server_url))
            .json(&req_body)
            .send()
            .await?;
        Ok(())
    }

    pub async fn update_project(&self, project: &Project) -> Result<(), Error> {
        let user_id = self.user_id.as_ref().ok_or(Error::NotLoggedIn)?;

        let req_body = json!({
          "projectId": project.project_id,
          "userId": user_id,
          "projectName": project.project_name,
          "colour": project.colour
        });

        let _response = self
            .client
            .post(format!("{}/update_project", self.server_url))
            .json(&req_body)
            .send()
            .await?;
        Ok(())
    }
}
