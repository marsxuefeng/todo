use crate::config::get_data_dir;
use crate::error::Result;
use crate::models::Todo;
use std::fs;
use std::io::Write;

pub struct JsonStore {
    pub path: std::path::PathBuf,
}

impl JsonStore {
    pub fn new() -> Self {
        Self {
            path: get_data_dir(),
        }
    }

    pub fn with_path(path: std::path::PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<Vec<Todo>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(&self.path)?;
        if content.trim().is_empty() {
            return Ok(Vec::new());
        }

        let todos: Vec<Todo> = serde_json::from_str(&content)?;
        Ok(todos)
    }

    pub fn save(&self, todos: &[Todo]) -> Result<()> {
        let json = serde_json::to_string_pretty(todos)?;

        // Ensure parent directory exists
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }

        // Atomic write: write to temp file first
        let temp_path = self.path.with_extension("json.tmp");
        {
            let mut file = fs::File::create(&temp_path)?;
            file.write_all(json.as_bytes())?;
            file.sync_all()?; // Ensure data is written to disk
        }

        // Rename to actual location (atomic on most filesystems)
        fs::rename(&temp_path, &self.path)?;

        Ok(())
    }
}

impl Default for JsonStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_save_load() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("test.json");
        let store = JsonStore::with_path(path);

        let todos = vec![
            Todo::new(1, "First todo".to_string()),
            Todo::new(2, "Second todo".to_string()),
        ];

        store.save(&todos).unwrap();
        let loaded = store.load().unwrap();

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].title, "First todo");
        assert_eq!(loaded[1].title, "Second todo");
    }

    #[test]
    fn test_empty_file() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("empty.json");
        let store = JsonStore::with_path(path);

        let loaded = store.load().unwrap();
        assert!(loaded.is_empty());
    }
}