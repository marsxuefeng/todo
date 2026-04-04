use clap::{Parser, Subcommand};
use std::process;

mod config;
mod error;
mod models;
mod storage;
mod ui;

use storage::JsonStore;

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "A fast, keyboard-driven todo tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the TUI (terminal user interface)
    Tui,
    /// Add a new todo
    Add {
        /// The todo content (use #tag for tags)
        content: String,
    },
    /// List all todos
    List,
    /// Mark a todo as completed
    Done {
        /// The todo ID
        id: u32,
    },
    /// Delete a todo
    Rm {
        /// The todo ID
        id: u32,
    },
    /// Toggle todo completion
    Toggle {
        /// The todo ID
        id: u32,
    },
    /// Search todos
    Search {
        /// Search query
        query: String,
    },
}

fn main() {
    let cli = Cli::parse();

    let store = JsonStore::new();

    match cli.command {
        Some(Commands::Tui) => {
            if let Err(e) = ui::run_tui() {
                eprintln!("TUI Error: {}", e);
                process::exit(1);
            }
        }
        Some(Commands::Add { content }) => {
            let todos = match store.load() {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Error loading todos: {}", e);
                    process::exit(1);
                }
            };

            let mut next_id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;

            // Parse title and tags
            let mut tags = Vec::new();
            let mut title_parts = Vec::new();
            for word in content.split_whitespace() {
                if word.starts_with('#') && word.len() > 1 {
                    tags.push(word[1..].to_string());
                } else {
                    title_parts.push(word);
                }
            }
            let title = title_parts.join(" ");

            if title.is_empty() {
                eprintln!("Error: todo title cannot be empty");
                process::exit(1);
            }

            let todo = models::Todo::new(next_id, title).with_tags(tags);
            let mut new_todos = todos;
            new_todos.push(todo);

            if let Err(e) = store.save(&new_todos) {
                eprintln!("Error saving todos: {}", e);
                process::exit(1);
            }

            println!("Added todo #{}", next_id);
        }
        Some(Commands::List) => {
            let todos = match store.load() {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Error loading todos: {}", e);
                    process::exit(1);
                }
            };

            if todos.is_empty() {
                println!("No todos yet. Add one with `todo add \"task #tag\"`");
                return;
            }

            for todo in &todos {
                let status = if todo.completed { "✓" } else { " " };
                let tags_str = if todo.tags.is_empty() {
                    String::new()
                } else {
                    format!(" {}", todo.tags.iter().map(|t| format!("#{}", t)).collect::<Vec<_>>().join(" "))
                };
                println!("[{}] {}{} {}", todo.id, status, todo.title, tags_str);
            }

            let active = todos.iter().filter(|t| !t.completed).count();
            println!("\n{} active, {} completed", active, todos.len() - active);
        }
        Some(Commands::Done { id }) => {
            let mut todos = match store.load() {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Error loading todos: {}", e);
                    process::exit(1);
                }
            };

            let mut found = false;
            for todo in &mut todos {
                if todo.id == id {
                    todo.completed = true;
                    found = true;
                    break;
                }
            }

            if !found {
                eprintln!("Error: todo #{} not found", id);
                process::exit(1);
            }

            if let Err(e) = store.save(&todos) {
                eprintln!("Error saving todos: {}", e);
                process::exit(1);
            }

            println!("Marked todo #{} as completed", id);
        }
        Some(Commands::Rm { id }) => {
            let mut todos = match store.load() {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Error loading todos: {}", e);
                    process::exit(1);
                }
            };

            let initial_len = todos.len();
            todos.retain(|t| t.id != id);

            if todos.len() == initial_len {
                eprintln!("Error: todo #{} not found", id);
                process::exit(1);
            }

            if let Err(e) = store.save(&todos) {
                eprintln!("Error saving todos: {}", e);
                process::exit(1);
            }

            println!("Deleted todo #{}", id);
        }
        Some(Commands::Toggle { id }) => {
            let mut todos = match store.load() {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Error loading todos: {}", e);
                    process::exit(1);
                }
            };

            let mut found = false;
            for todo in &mut todos {
                if todo.id == id {
                    todo.completed = !todo.completed;
                    found = true;
                    break;
                }
            }

            if !found {
                eprintln!("Error: todo #{} not found", id);
                process::exit(1);
            }

            if let Err(e) = store.save(&todos) {
                eprintln!("Error saving todos: {}", e);
                process::exit(1);
            }

            println!("Toggled todo #{}", id);
        }
        Some(Commands::Search { query }) => {
            let todos = match store.load() {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Error loading todos: {}", e);
                    process::exit(1);
                }
            };

            let query_lower = query.to_lowercase();
            let results: Vec<_> = todos
                .iter()
                .filter(|t| {
                    t.title.to_lowercase().contains(&query_lower)
                        || t.tags.iter().any(|tag| tag.to_lowercase().contains(&query_lower))
                })
                .collect();

            if results.is_empty() {
                println!("No todos found matching '{}'", query);
                return;
            }

            for todo in &results {
                let status = if todo.completed { "✓" } else { " " };
                let tags_str = if todo.tags.is_empty() {
                    String::new()
                } else {
                    format!(" {}", todo.tags.iter().map(|t| format!("#{}", t)).collect::<Vec<_>>().join(" "))
                };
                println!("[{}] {}{} {}", todo.id, status, todo.title, tags_str);
            }

            println!("\n{} results", results.len());
        }
        None => {
            // Default to TUI
            if let Err(e) = ui::run_tui() {
                eprintln!("TUI Error: {}", e);
                process::exit(1);
            }
        }
    }
}