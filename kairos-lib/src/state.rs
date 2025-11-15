use anyhow::Result;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;

use crate::{
    api::ApiClient,
    models::{Project, Session, User},
    ExternalApi, OauthUser,
};

#[derive(Debug)]
pub struct AppStateInner {
    pub user: User,
    pub projects: Vec<Project>,
    pub sessions: Vec<Session>,
    pub api_client: ApiClient,
    pub extern_api: Option<HashMap<ExternalApi, String>>,
    pub current_project: Project,
}

#[derive(Debug)]
pub struct AppState(pub Arc<RwLock<AppStateInner>>);

//NOTE: All the business logic (+ calucalations) and states will be handled on the rust side only.
//Flutter will be solely responsible for UI and UI related states.

impl AppState {
    pub async fn new(server_url: &str, oauth_user: &OauthUser) -> Result<Self> {
        // TODO: Hydrate the peristent state
        let mut api_client = ApiClient::new(server_url);
        let user = api_client.login_user(oauth_user).await?;
        println!("login done got {user:?}");

        // let user = api_client.get_user().await?;
        let projects = api_client.get_projects().await?;

        // TODO: here it would be better to preload the latest 50 sessions and store in the state.
        // When user scrolls post 40 session cards we can fetch the next 50 sessions batch but not store them,
        // that will be stored on the flutter side by appending the list. The will be cleared after
        // closing the sessions window ofc
        let sessions = api_client.get_sessions().await?;
        let extern_api = Some(HashMap::from([(
            ExternalApi::Todoist,
            "".to_string(),
        )]));
        let current_project = projects.clone().first().unwrap().to_owned();
        Ok(Self(Arc::new(RwLock::new(AppStateInner {
            user,
            projects,
            sessions,
            api_client,
            extern_api,
            current_project,
        }))))
    }
}
