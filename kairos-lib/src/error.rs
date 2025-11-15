use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("AppState not initialized")]
    UninitializedState,
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("State already initialized")]
    AlreadyInitialized,
    #[error("Concurrency error: {0}")]
    LockError(String),
    #[error("No tasks found")]
    NoTasksFound,
    #[error("User not logged in")]
    NotLoggedIn,
    #[error("Internal error: {0}")]
    InternalError(String),
    #[error("Invalid token")]
    InvalidToken,
}
