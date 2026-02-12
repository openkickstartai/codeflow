# CodeFlow

High-performance CLI tool for streamlined code workflow management with Kanban boards, task tracking, and real-time collaboration features built in Rust.

## Features

- 📋 **Interactive Kanban Board**: Visualize your tasks across todo, in-progress, review, and done columns
- 🔗 **Git Integration**: Automatically link git commits to tasks for better traceability
- ⚡ **Fast CLI Interface**: Built in Rust for minimal overhead and maximum performance
- 🎯 **Task Management**: Create, move, and track tasks with detailed information
- 📊 **Workflow Visualization**: Clear, colorful display of your project status

## Installation

```bash
# Clone the repository
git clone <repository-url>
cd codeflow

# Build and install
cargo build --release
cargo install --path .
```

## Quick Start

```bash
# Initialize a new CodeFlow board in your project
codeflow init

# Add a new task
codeflow add "Implement user authentication" "Add JWT-based auth system"

# View your Kanban board
codeflow board

# Move a task to in-progress
codeflow move 1 in-progress

# Link current git commit to a task
codeflow link 1

# Show detailed task information
codeflow show 1
```

## Commands

- `codeflow init` - Initialize a new CodeFlow board
- `codeflow board` - Display the current Kanban board
- `codeflow add <title> [description]` - Add a new task
- `codeflow move <task_id> <column>` - Move task between columns (todo, in-progress, review, done)
- `codeflow link <task_id>` - Link current git commit to a task
- `codeflow show <task_id>` - Show detailed task information

## Project Structure

```
src/
├── main.rs          # CLI entry point and command handling
├── lib.rs           # Library root with common functionality
├── board.rs         # Kanban board implementation
├── task.rs          # Task management and data structures
├── git.rs           # Git integration for commit linking
└── error.rs         # Error handling and custom error types
```

## Configuration

CodeFlow creates a `.codeflow` directory in your project root containing:
- `board.json` - Your Kanban board data with tasks and their states

## Development

```bash
# Run tests
cargo test

# Run with debug output
cargo run -- board

# Format code
cargo fmt

# Run clippy for linting
cargo clippy
```

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests if applicable
5. Submit a pull request

## License

MIT License - see LICENSE file for details.