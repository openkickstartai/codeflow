//! Task management for CodeFlow

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use colorful::{Color, Colorful};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskStatus {
    Todo,
    InProgress,
    Review,
    Done,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub description: Option<String>,
    pub status: TaskStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub linked_commits: Vec<String>,
}

impl Task {
    /// Create a new task
    pub fn new(title: String, description: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: 0, // Will be set by the board
            title,
            description,
            status: TaskStatus::Todo,
            created_at: now,
            updated_at: now,
            linked_commits: Vec::new(),
        }
    }
    
    /// Update task status based on column
    pub fn update_status_from_column(&mut self, column: &str) {
        self.status = match column {
            "todo" => TaskStatus::Todo,
            "in-progress" => TaskStatus::InProgress,
            "review" => TaskStatus::Review,
            "done" => TaskStatus::Done,
            _ => self.status.clone(),
        };
        self.updated_at = Utc::now();
    }
    
    /// Link a git commit to this task
    pub fn link_commit(&mut self, commit_hash: String) {
        if !self.linked_commits.contains(&commit_hash) {
            self.linked_commits.push(commit_hash);
            self.updated_at = Utc::now();
        }
    }
    
    /// Display detailed task information
    pub fn display_detailed(&self) {
        let status_color = match self.status {
            TaskStatus::Todo => Color::Yellow,
            TaskStatus::InProgress => Color::Blue,
            TaskStatus::Review => Color::Magenta,
            TaskStatus::Done => Color::Green,
        };
        
        println!("\n{} #{}", "📝 Task".color(Color::Cyan).bold(), self.id);
        println!("{}", "─".repeat(40));
        println!("Title: {}", self.title.bold());
        
        if let Some(desc) = &self.description {
            println!("Description: {}", desc);
        }
        
        println!("Status: {}", format!("{:?}", self.status).color(status_color).bold());
        println!("Created: {}", self.created_at.format("%Y-%m-%d %H:%M:%S UTC"));
        println!("Updated: {}", self.updated_at.format("%Y-%m-%d %H:%M:%S UTC"));
        
        if !self.linked_commits.is_empty() {
            println!("\nLinked Commits:");
            for commit in &self.linked_commits {
                println!("  • {}", commit.color(Color::Green));
            }
        }
        println!();
    }
}