use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TaskflowError {
    #[error("task not found: {0}")]
    NotFound(u32),

    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error(transparent)]
    Io(#[from] io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, TaskflowError>;
