use super::Todo;

#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    All,
    Active,
    Completed,
    ByTag(String),
    Search(String),
}

impl Filter {
    pub fn display_name(&self) -> &str {
        match self {
            Filter::All => "All",
            Filter::Active => "Active",
            Filter::Completed => "Completed",
            Filter::ByTag(tag) => tag,
            Filter::Search(query) => query,
        }
    }

    pub fn matches(&self, todo: &Todo) -> bool {
        match self {
            Filter::All => true,
            Filter::Active => !todo.completed,
            Filter::Completed => todo.completed,
            Filter::ByTag(tag) => todo.tags.contains(tag),
            Filter::Search(query) => {
                let query_lower = query.to_lowercase();
                todo.title.to_lowercase().contains(&query_lower)
                    || todo.tags.iter().any(|t| t.to_lowercase().contains(&query_lower))
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ViewMode {
    List,
    Edit(usize),
    Search,
    Help,
    NewTodo,
}

#[derive(Debug)]
pub struct AppState {
    pub todos: Vec<Todo>,
    pub filter: Filter,
    pub view: ViewMode,
    pub selected_index: usize,
    pub next_id: u32,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            todos: Vec::new(),
            filter: Filter::All,
            view: ViewMode::List,
            selected_index: 0,
            next_id: 1,
        }
    }

    pub fn filtered_todos(&self) -> Vec<&Todo> {
        self.todos.iter().filter(|t| self.filter.matches(t)).collect()
    }

    pub fn selected_todo(&self) -> Option<&Todo> {
        let filtered = self.filtered_todos();
        filtered.get(self.selected_index).copied()
    }

    pub fn selected_todo_mut(&mut self) -> Option<&mut Todo> {
        let filtered: Vec<&Todo> = self.todos.iter().filter(|t| self.filter.matches(t)).collect();
        if let Some(todo) = filtered.get(self.selected_index) {
            let id = todo.id;
            self.todos.iter_mut().find(|t| t.id == id)
        } else {
            None
        }
    }

    pub fn add_todo(&mut self, title: String, tags: Vec<String>) {
        let todo = Todo::new(self.next_id, title).with_tags(tags);
        self.next_id += 1;
        self.todos.push(todo);
    }

    pub fn delete_todo(&mut self) -> bool {
        let filtered: Vec<&Todo> = self.filtered_todos();
        if let Some(todo) = filtered.get(self.selected_index) {
            let id = todo.id;
            self.todos.retain(|t| t.id != id);
            if self.selected_index >= self.filtered_todos().len() && self.selected_index > 0 {
                self.selected_index -= 1;
            }
            true
        } else {
            false
        }
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self) {
        let count = self.filtered_todos().len();
        if self.selected_index < count.saturating_sub(1) {
            self.selected_index += 1;
        }
    }

    pub fn move_to_top(&mut self) {
        self.selected_index = 0;
    }

    pub fn move_to_bottom(&mut self) {
        let count = self.filtered_todos().len();
        if count > 0 {
            self.selected_index = count - 1;
        }
    }

    pub fn set_filter(&mut self, filter: Filter) {
        self.filter = filter;
        self.selected_index = 0;
        self.view = ViewMode::List;
    }

    pub fn clear_filter(&mut self) {
        self.filter = Filter::All;
        self.selected_index = 0;
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}