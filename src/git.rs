//! Git integration for CodeFlow

use crate::error::{CodeFlowError, Result};
use git2::{Repository, Oid};
use std::env;

pub struct GitIntegration {
    repo: Option<Repository>,
}

impl GitIntegration {
    /// Create a new git integration instance
    pub fn new() -> Self {
        let repo = Repository::open(env::current_dir().unwrap_or_default()).ok();
        Self { repo }
    }
    
    /// Link the current HEAD commit to a task
    pub async fn link_current_commit(&self, task_id: u32) -> Result<String> {
        let repo = self.repo.as_ref()
            .ok_or_else(|| CodeFlowError::Git("Not in a git repository".to_string()))?;
        
        let head = repo.head()
            .map_err(|e| CodeFlowError::Git(format!("Failed to get HEAD: {}", e)))?;
        
        let commit_oid = head.target()
            .ok_or_else(|| CodeFlowError::Git("HEAD has no target".to_string()))?;
        
        let commit = repo.find_commit(commit_oid)
            .map_err(|e| CodeFlowError::Git(format!("Failed to find commit: {}", e)))?;
        
        let commit_hash = commit_oid.to_string();
        
        // Update commit message to include task reference if not already present
        let current_message = commit.message().unwrap_or("");
        let task_ref = format!("[CF-{}]", task_id);
        
        if !current_message.contains(&task_ref) {
            // Note: In a real implementation, you might want to amend the commit
            // or create a note. For now, we'll just return the commit hash.
            println!("💡 Tip: Consider amending your commit message to include {}", task_ref);
        }
        
        Ok(commit_hash)
    }
    
    /// Get the current branch name
    pub fn get_current_branch(&self) -> Result<String> {
        let repo = self.repo.as_ref()
            .ok_or_else(|| CodeFlowError::Git("Not in a git repository".to_string()))?;
        
        let head = repo.head()
            .map_err(|e| CodeFlowError::Git(format!("Failed to get HEAD: {}", e)))?;
        
        let branch_name = head.shorthand()
            .ok_or_else(|| CodeFlowError::Git("Failed to get branch name".to_string()))?;
        
        Ok(branch_name.to_string())
    }
    
    /// Check if the repository has uncommitted changes
    pub fn has_uncommitted_changes(&self) -> Result<bool> {
        let repo = self.repo.as_ref()
            .ok_or_else(|| CodeFlowError::Git("Not in a git repository".to_string()))?;
        
        let statuses = repo.statuses(None)
            .map_err(|e| CodeFlowError::Git(format!("Failed to get repository status: {}", e)))?;
        
        Ok(!statuses.is_empty())
    }
    
    /// Get recent commits with their messages
    pub fn get_recent_commits(&self, count: usize) -> Result<Vec<(String, String)>> {
        let repo = self.repo.as_ref()
            .ok_or_else(|| CodeFlowError::Git("Not in a git repository".to_string()))?;
        
        let mut revwalk = repo.revwalk()
            .map_err(|e| CodeFlowError::Git(format!("Failed to create revwalk: {}", e)))?;
        
        revwalk.push_head()
            .map_err(|e| CodeFlowError::Git(format!("Failed to push HEAD: {}", e)))?;
        
        let mut commits = Vec::new();
        
        for (i, oid_result) in revwalk.enumerate() {
            if i >= count {
                break;
            }
            
            let oid = oid_result
                .map_err(|e| CodeFlowError::Git(format!("Failed to get commit OID: {}", e)))?;
            
            let commit = repo.find_commit(oid)
                .map_err(|e| CodeFlowError::Git(format!("Failed to find commit: {}", e)))?;
            
            let hash = oid.to_string();
            let message = commit.message().unwrap_or("<no message>").trim().to_string();
            
            commits.push((hash, message));
        }
        
        Ok(commits)
    }
}