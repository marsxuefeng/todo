use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: u32,
    pub title: String,
    pub completed: bool,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Todo {
    pub fn new(id: u32, title: String) -> Self {
        let now = Utc::now();
        Self {
            id,
            title,
            completed: false,
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn toggle(&mut self) {
        self.completed = !self.completed;
        self.updated_at = Utc::now();
    }

    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
            self.updated_at = Utc::now();
        }
    }

    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| t != tag);
        self.updated_at = Utc::now();
    }

    pub fn update_title(&mut self, title: String) {
        self.title = title;
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_todo_creation() {
        let todo = Todo::new(1, "Test todo".to_string());
        assert_eq!(todo.id, 1);
        assert_eq!(todo.title, "Test todo");
        assert!(!todo.completed);
        assert!(todo.tags.is_empty());
    }

    #[test]
    fn test_toggle() {
        let mut todo = Todo::new(1, "Test".to_string());
        assert!(!todo.completed);
        todo.toggle();
        assert!(todo.completed);
        todo.toggle();
        assert!(!todo.completed);
    }

    #[test]
    fn test_add_tag() {
        let mut todo = Todo::new(1, "Test".to_string());
        todo.add_tag("work".to_string());
        assert_eq!(todo.tags, vec!["work"]);
        // Duplicate should not add
        todo.add_tag("work".to_string());
        assert_eq!(todo.tags, vec!["work"]);
    }

    #[test]
    fn test_remove_tag() {
        let mut todo = Todo::new(1, "Test".to_string());
        todo.tags = vec!["work".to_string(), "home".to_string()];
        todo.remove_tag("work");
        assert_eq!(todo.tags, vec!["home"]);
    }
}