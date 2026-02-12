//! Error handling for CodeFlow

use std::fmt;

/// Result type alias for CodeFlow operations
pub type Result<T> = std::result::Result<T, CodeFlowError>;

/// CodeFlow error types
#[derive(Debug)]
pub enum CodeFlowError {
    /// IO operation failed
    Io(String),
    /// Serialization/deserialization error
    Serialization(String),
    /// Git operation error
    Git(String),
    /// Board not found
    BoardNotFound,
    /// Task not found
    TaskNotFound(u32),
    /// Invalid column name
    InvalidColumn(String),
    /// Configuration error
    Config(String),
}

impl fmt::Display for CodeFlowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CodeFlowError::Io(msg) => write!(f, "IO error: {}", msg),
            CodeFlowError::Serialization(msg) => write!(f, "Serialization error: {}", msg),
            CodeFlowError::Git(msg) => write!(f, "Git error: {}", msg),
            CodeFlowError::BoardNotFound => write!(f, "Board not found. Run 'codeflow init' to create a new board."),
            CodeFlowError::TaskNotFound(id) => write!(f, "Task {} not found", id),
            CodeFlowError::InvalidColumn(column) => write!(f, "Invalid column '{}'. Valid columns are: todo, in-progress, review, done", column),
            CodeFlowError::Config(msg) => write!(f, "Configuration error: {}", msg),
        }
    }
}

impl std::error::Error for CodeFlowError {}

/// Convert from std::io::Error
impl From<std::io::Error> for CodeFlowError {
    fn from(error: std::io::Error) -> Self {
        CodeFlowError::Io(error.to_string())
    }
}

/// Convert from serde_json::Error
impl From<serde_json::Error> for CodeFlowError {
    fn from(error: serde_json::Error) -> Self {
        CodeFlowError::Serialization(error.to_string())
    }
}

/// Convert from git2::Error
impl From<git2::Error> for CodeFlowError {
    fn from(error: git2::Error) -> Self {
        CodeFlowError::Git(error.to_string())
    }
}