pub mod config;
pub mod error;
pub mod models;
pub mod storage;
pub mod ui;

pub use error::{Error, Result};
pub use models::{AppState, Filter, Todo, ViewMode};
pub use storage::JsonStore;
pub use ui::run_tui;