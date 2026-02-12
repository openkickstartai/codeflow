//! CodeFlow - High-performance CLI tool for streamlined code workflow management
//! 
//! This crate provides functionality for managing Kanban boards, tasks, and git integration
//! for efficient code workflow management.

pub mod board;
pub mod task;
pub mod git;
pub mod error;

pub use board::Board;
pub use task::{Task, TaskStatus};
pub use git::GitIntegration;
pub use error::{CodeFlowError, Result};

/// Default configuration directory name
pub const CONFIG_DIR: &str = ".codeflow";

/// Default board file name
pub const BOARD_FILE: &str = "board.json";

/// Available Kanban columns
pub const COLUMNS: &[&str] = &["todo", "in-progress", "review", "done"];

/// Initialize the codeflow configuration directory
pub async fn init_config_dir() -> Result<std::path::PathBuf> {
    let current_dir = std::env::current_dir()
        .map_err(|e| CodeFlowError::Io(format!("Failed to get current directory: {}", e)))?;
    
    let config_path = current_dir.join(CONFIG_DIR);
    
    if !config_path.exists() {
        tokio::fs::create_dir_all(&config_path).await
            .map_err(|e| CodeFlowError::Io(format!("Failed to create config directory: {}", e)))?;
    }
    
    Ok(config_path)
}