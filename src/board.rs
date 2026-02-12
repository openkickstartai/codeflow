//! Kanban board implementation for CodeFlow

use crate::{task::Task, error::{CodeFlowError, Result}, CONFIG_DIR, BOARD_FILE, COLUMNS};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use colorful::{Color, Colorful};

#[derive(Debug, Serialize, Deserialize)]
pub struct Board {
    pub tasks: HashMap<u32, Task>,
    pub columns: HashMap<String, Vec<u32>>,
    pub next_id: u32,
}

impl Board {
    /// Create a new empty board
    pub fn new() -> Self {
        let mut columns = HashMap::new();
        for column in COLUMNS {
            columns.insert(column.to_string(), Vec::new());
        }
        
        Self {
            tasks: HashMap::new(),
            columns,
            next_id: 1,
        }
    }
    
    /// Initialize a new board and save it to disk
    pub async fn init() -> Result<()> {
        let board = Self::new();
        board.save().await
    }
    
    /// Load board from disk
    pub async fn load() -> Result<Self> {
        let config_path = crate::init_config_dir().await?;
        let board_path = config_path.join(BOARD_FILE);
        
        if !board_path.exists() {
            return Err(CodeFlowError::BoardNotFound);
        }
        
        let content = tokio::fs::read_to_string(&board_path).await
            .map_err(|e| CodeFlowError::Io(format!("Failed to read board file: {}", e)))?;
        
        serde_json::from_str(&content)
            .map_err(|e| CodeFlowError::Serialization(format!("Failed to parse board: {}", e)))
    }
    
    /// Save board to disk
    pub async fn save(&self) -> Result<()> {
        let config_path = crate::init_config_dir().await?;
        let board_path = config_path.join(BOARD_FILE);
        
        let content = serde_json::to_string_pretty(self)
            .map_err(|e| CodeFlowError::Serialization(format!("Failed to serialize board: {}", e)))?;
        
        tokio::fs::write(&board_path, content).await
            .map_err(|e| CodeFlowError::Io(format!("Failed to write board file: {}", e)))
    }
    
    /// Add a new task to the board
    pub fn add_task(&mut self, mut task: Task) {
        task.id = self.next_id;
        self.tasks.insert(self.next_id, task);
        self.columns.get_mut("todo").unwrap().push(self.next_id);
        self.next_id += 1;
    }
    
    /// Move a task between columns
    pub fn move_task(&mut self, task_id: u32, target_column: &str) -> Result<()> {
        if !COLUMNS.contains(&target_column) {
            return Err(CodeFlowError::InvalidColumn(target_column.to_string()));
        }
        
        if !self.tasks.contains_key(&task_id) {
            return Err(CodeFlowError::TaskNotFound(task_id));
        }
        
        // Remove from current column
        for column_tasks in self.columns.values_mut() {
            column_tasks.retain(|&id| id != task_id);
        }
        
        // Add to target column
        self.columns.get_mut(target_column).unwrap().push(task_id);
        
        // Update task status
        if let Some(task) = self.tasks.get_mut(&task_id) {
            task.update_status_from_column(target_column);
        }
        
        Ok(())
    }
    
    /// Get a task by ID
    pub fn get_task(&self, task_id: u32) -> Option<&Task> {
        self.tasks.get(&task_id)
    }
    
    /// Display the Kanban board
    pub fn display(&self) {
        println!("\n{}", "📋 CodeFlow Kanban Board".color(Color::Cyan).bold());
        println!("{}", "─".repeat(80));
        
        for column in COLUMNS {
            let column_color = match *column {
                "todo" => Color::Yellow,
                "in-progress" => Color::Blue,
                "review" => Color::Magenta,
                "done" => Color::Green,
                _ => Color::White,
            };
            
            println!("\n{}", column.to_uppercase().color(column_color).bold());
            println!("{}", "─".repeat(20));
            
            if let Some(task_ids) = self.columns.get(column) {
                if task_ids.is_empty() {
                    println!("  (empty)");
                } else {
                    for &task_id in task_ids {
                        if let Some(task) = self.tasks.get(&task_id) {
                            println!("  #{} {}", task_id, task.title);
                        }
                    }
                }
            }
        }
        println!();
    }
}