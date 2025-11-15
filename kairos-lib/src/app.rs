use std::sync::{Arc, OnceLock};

use chrono::{DateTime, Utc};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{
    auth, state::AppStateInner, AppState, Error, ExternalApi, Project, Session, Task, User,
};

static APP_STATE: OnceLock<Arc<RwLock<AppStateInner>>> = OnceLock::new();

pub async fn init_app_state(server_url: &str) -> anyhow::Result<()> {
    let client_id = "";
    let client_secret = "";
    let redirect_port = 50002;
    let oauth_user = auth::login_user(client_id, client_secret, redirect_port).await;
    if let Ok(oauth_user) = oauth_user {
        println!("app got {oauth_user:?}");
        let app_state = AppState::new(server_url, &oauth_user).await?;
        println!("app state ready");
        let arc_state = Arc::clone(&app_state.0);
        APP_STATE
            .set(arc_state)
            .map_err(|_| anyhow::anyhow!("AppState already initialized"))?;
        println!("app state init");
        return Ok(());
    }
    Err(anyhow::Error::msg("Oauth failed"))
}

fn app_state() -> &'static Arc<RwLock<AppStateInner>> {
    APP_STATE.get().expect("AppState not initialized")
}

pub async fn get_user() -> User {
    app_state().read().await.user.clone()
}

pub async fn get_projects() -> Vec<Project> {
    app_state().read().await.projects.clone()
}

pub async fn get_current_project() -> Project {
    app_state().read().await.current_project.clone()
}

pub async fn set_current_project(project_id: Uuid) -> Result<(), Error> {
    let mut state = app_state().write().await;
    state.current_project = state
        .projects
        .iter()
        .find(|p| p.project_id == project_id)
        .unwrap()
        .to_owned();
    Ok(())
}

pub async fn set_current_project_by_name(project_name: &str) -> Result<(), Error> {
    let mut state = app_state().write().await;
    state.current_project = state
        .projects
        .iter()
        .find(|p| p.project_name == project_name)
        .unwrap()
        .to_owned();
    Ok(())
}

pub async fn get_todays_sessions() -> Vec<Session> {
    let sessions = get_sessions().await;
    sessions
        .into_iter()
        .filter(|session| session.started_at.date_naive() == chrono::Utc::now().date_naive())
        .collect::<Vec<Session>>()
}

pub async fn get_weeks_sessions() -> Vec<Session> {
    let sessions = get_sessions().await;
    sessions
        .into_iter()
        .filter(|session| {
            session.started_at.date_naive().week(chrono::Weekday::Mon)
                == chrono::Utc::now().date_naive().week(chrono::Weekday::Mon)
        })
        .collect::<Vec<Session>>()
}

pub async fn get_sessions() -> Vec<Session> {
    let state = app_state().read().await;
    state.sessions.clone()
}

pub async fn get_active_session() -> Result<Session, Error> {
    let state = app_state().read().await;
    state.api_client.get_active_session().await
}

pub async fn get_today_total() -> Result<u32, Error> {
    let state = app_state().read().await;
    state.api_client.get_today_total().await
}

pub async fn get_current_task() -> Result<Task, Error> {
    let state = app_state().read().await;

    let todoist_secret = state
        .extern_api
        .as_ref()
        .and_then(|map| map.get(&ExternalApi::Todoist))
        .take();

    state
        .api_client
        .get_current_task(todoist_secret.unwrap())
        .await
}

pub async fn add_project(project: &Project) -> Result<(), Error> {
    let state = app_state().read().await;
    let updated_projects = {
        let api = &state.api_client;
        api.add_project(project).await?;
        api.get_projects().await?
    };

    app_state().write().await.projects = updated_projects;
    Ok(())
}

pub async fn add_session(project_id: Uuid, session: &Session) -> Result<(), Error> {
    let updated_sessions = {
        let state_reader = app_state().read().await;
        let api = &state_reader.api_client;
        api.add_session(&project_id, session).await?;
        api.get_sessions().await?
    };

    app_state().write().await.sessions = updated_sessions;

    Ok(())
}

pub async fn start_session_at(
    project_name: &str,
    session_start: DateTime<Utc>,
) -> Result<(), Error> {
    let updated_sessions = {
        let state_reader = app_state().read().await;
        let projects = get_projects().await;
        let project_id = projects
            .iter()
            .find(|p| p.project_name == project_name)
            .unwrap()
            .project_id;
        let session = Session {
            session_id: Uuid::new_v4(),
            user_id: get_user().await.user_id,
            project_id,
            started_at: session_start,
            ended_at: None,
            duration: 0,
        };
        let api = &state_reader.api_client;
        api.add_session(&project_id, &session).await?;
        api.get_sessions().await?
    };

    app_state().write().await.sessions = updated_sessions;

    Ok(())
}

pub async fn update_session(project_id: Uuid, session: &Session) -> Result<(), Error> {
    let updated_sessions = {
        let state_reader = app_state().read().await;
        let api = &state_reader.api_client;
        api.update_session(&project_id, session).await?;
        api.get_sessions().await?
    };

    app_state().write().await.sessions = updated_sessions;
    Ok(())
}

pub async fn update_project(project: &Project) -> Result<(), Error> {
    let updated_sessions = {
        let state_reader = app_state().read().await;
        let api = &state_reader.api_client;
        api.update_project(project).await?;
        api.get_sessions().await?
    };

    app_state().write().await.sessions = updated_sessions;
    Ok(())
}
