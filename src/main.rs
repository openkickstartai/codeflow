use clap::{Parser, Subcommand};
use codeflow::{board::Board, task::Task, git::GitIntegration};
use std::process;

#[derive(Parser)]
#[command(name = "codeflow")]
#[command(about = "High-performance CLI tool for streamlined code workflow management")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new codeflow board
    Init,
    /// Show the current Kanban board
    Board,
    /// Add a new task
    Add { title: String, description: Option<String> },
    /// Move task between columns
    Move { task_id: u32, column: String },
    /// Link current git commit to a task
    Link { task_id: u32 },
    /// Show task details
    Show { task_id: u32 },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Init => {
            match Board::init().await {
                Ok(_) => println!("✅ CodeFlow board initialized successfully!"),
                Err(e) => {
                    eprintln!("❌ Failed to initialize board: {}", e);
                    process::exit(1);
                }
            }
        }
        Commands::Board => {
            match Board::load().await {
                Ok(board) => board.display(),
                Err(e) => {
                    eprintln!("❌ Failed to load board: {}", e);
                    process::exit(1);
                }
            }
        }
        Commands::Add { title, description } => {
            match Board::load().await {
                Ok(mut board) => {
                    let task = Task::new(title, description);
                    board.add_task(task);
                    if let Err(e) = board.save().await {
                        eprintln!("❌ Failed to save board: {}", e);
                        process::exit(1);
                    }
                    println!("✅ Task added successfully!");
                }
                Err(e) => {
                    eprintln!("❌ Failed to load board: {}", e);
                    process::exit(1);
                }
            }
        }
        Commands::Move { task_id, column } => {
            match Board::load().await {
                Ok(mut board) => {
                    if let Err(e) = board.move_task(task_id, &column) {
                        eprintln!("❌ Failed to move task: {}", e);
                        process::exit(1);
                    }
                    if let Err(e) = board.save().await {
                        eprintln!("❌ Failed to save board: {}", e);
                        process::exit(1);
                    }
                    println!("✅ Task moved to {} successfully!", column);
                }
                Err(e) => {
                    eprintln!("❌ Failed to load board: {}", e);
                    process::exit(1);
                }
            }
        }
        Commands::Link { task_id } => {
            let git = GitIntegration::new();
            match git.link_current_commit(task_id).await {
                Ok(commit_hash) => println!("✅ Linked commit {} to task {}", commit_hash, task_id),
                Err(e) => {
                    eprintln!("❌ Failed to link commit: {}", e);
                    process::exit(1);
                }
            }
        }
        Commands::Show { task_id } => {
            match Board::load().await {
                Ok(board) => {
                    if let Some(task) = board.get_task(task_id) {
                        task.display_detailed();
                    } else {
                        eprintln!("❌ Task {} not found", task_id);
                        process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("❌ Failed to load board: {}", e);
                    process::exit(1);
                }
            }
        }
    }
}