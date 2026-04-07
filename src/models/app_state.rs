use super::{Priority, Todo};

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
    Edit(String),
    Search,
    Help,
    NewTodo,
    DeleteConfirm,
    PendingG,  // Waiting for second 'g' in gg (vim-style)
    PendingD,  // Waiting for second 'd' in dd (vim-style delete)
    ColonCommand,  // Vim-style command mode (:wq, :q!)
    TagCloud,  // Tag cloud view for navigation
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

    pub fn add_todo(&mut self, title: String, tags: Vec<String>, priority: Option<Priority>) {
        let mut todo = Todo::new(self.next_id, title).with_tags(tags);
        if let Some(p) = priority {
            todo.priority = p;
        }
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

    pub fn sorted_filtered_todos(&self) -> Vec<&Todo> {
        let mut filtered: Vec<&Todo> = self.filtered_todos();
        filtered.sort_by(|a, b| {
            b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id))
        });
        filtered
    }

    /// Get all tags with their usage count, sorted by count (desc) then name (asc)
    pub fn get_all_tags(&self) -> Vec<(String, u32)> {
        use std::collections::HashMap;
        let mut tag_counts: HashMap<String, u32> = HashMap::new();
        for todo in &self.todos {
            for tag in &todo.tags {
                *tag_counts.entry(tag.clone()).or_insert(0) += 1;
            }
        }
        let mut tags: Vec<(String, u32)> = tag_counts.into_iter().collect();
        tags.sort_by(|a, b| {
            b.1.cmp(&a.1).then_with(|| a.0.cmp(&a.0))
        });
        tags
    }

    pub fn cycle_priority(&mut self) {
        if let Some(todo) = self.selected_todo_mut() {
            todo.priority = match todo.priority {
                Priority::Low => Priority::Medium,
                Priority::Medium => Priority::High,
                Priority::High => Priority::Low,
            };
            todo.updated_at = chrono::Utc::now();
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod filter_tests {
    use super::*;

    // Test: Empty list - filter returns nothing
    #[test]
    fn test_filter_empty_list() {
        let state = AppState::new();
        let filtered = state.filtered_todos();
        assert!(filtered.is_empty(), "Empty list should return no results");
    }

    // Test: Empty list - Search filter on empty list
    #[test]
    fn test_filter_search_empty_list() {
        let mut state = AppState::new();
        state.set_filter(Filter::Search("test".to_string()));
        let filtered = state.filtered_todos();
        assert!(filtered.is_empty(), "Search on empty list should return nothing");
    }

    // Test: Empty list - Active filter on empty list
    #[test]
    fn test_filter_active_empty_list() {
        let mut state = AppState::new();
        state.set_filter(Filter::Active);
        let filtered = state.filtered_todos();
        assert!(filtered.is_empty(), "Active filter on empty list should return nothing");
    }

    // Test: Empty list - Completed filter on empty list
    #[test]
    fn test_filter_completed_empty_list() {
        let mut state = AppState::new();
        state.set_filter(Filter::Completed);
        let filtered = state.filtered_todos();
        assert!(filtered.is_empty(), "Completed filter on empty list should return nothing");
    }

    // Test: Single item list - All filter
    #[test]
    fn test_filter_all_single_item() {
        let mut state = AppState::new();
        state.add_todo("Test todo".to_string(), vec![], None);
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "All filter should return all items");
    }

    // Test: Single item list - Active filter with completed item
    #[test]
    fn test_filter_active_with_completed_item() {
        let mut state = AppState::new();
        state.add_todo("Test todo".to_string(), vec![], None);
        // Toggle to completed
        if let Some(todo) = state.todos.get_mut(0) {
            todo.completed = true;
        }
        state.set_filter(Filter::Active);
        let filtered = state.filtered_todos();
        assert!(filtered.is_empty(), "Active filter should not return completed items");
    }

    // Test: Single item list - Completed filter with active item
    #[test]
    fn test_filter_completed_with_active_item() {
        let mut state = AppState::new();
        state.add_todo("Test todo".to_string(), vec![], None);
        state.set_filter(Filter::Completed);
        let filtered = state.filtered_todos();
        assert!(filtered.is_empty(), "Completed filter should not return active items");
    }

    // Test: Filter by tag - empty tags list
    #[test]
    fn test_filter_by_tag_empty_tags() {
        let mut state = AppState::new();
        state.add_todo("Test todo".to_string(), vec![], None);
        state.set_filter(Filter::ByTag("work".to_string()));
        let filtered = state.filtered_todos();
        assert!(filtered.is_empty(), "Filter by tag should not match items without that tag");
    }

    // Test: Filter by tag - case sensitive (by design, unlike Search)
    #[test]
    fn test_filter_by_tag_case_sensitive() {
        let mut state = AppState::new();
        state.add_todo("Test todo".to_string(), vec!["Work".to_string()], None);
        state.set_filter(Filter::ByTag("work".to_string()));
        let filtered = state.filtered_todos();
        assert!(filtered.is_empty(), "ByTag filter is case sensitive (different from Search)");
    }

    // Test: Filter by tag - exact match
    #[test]
    fn test_filter_by_tag_exact_match() {
        let mut state = AppState::new();
        state.add_todo("Test todo".to_string(), vec!["work".to_string()], None);
        state.set_filter(Filter::ByTag("work".to_string()));
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Tag filter should match exact case");
    }

    // Test: Search filter - empty query
    #[test]
    fn test_filter_search_empty_query() {
        let mut state = AppState::new();
        state.add_todo("Test todo".to_string(), vec![], None);
        state.set_filter(Filter::Search("".to_string()));
        let filtered = state.filtered_todos();
        // Empty search query should return all (Filter::All behavior via matches)
        assert_eq!(filtered.len(), 1, "Empty search should return all items");
    }

    // Test: Search filter - partial match
    #[test]
    fn test_filter_search_partial_match() {
        let mut state = AppState::new();
        state.add_todo("Buy groceries".to_string(), vec![], None);
        state.add_todo("Walk dog".to_string(), vec![], None);
        state.set_filter(Filter::Search("buy".to_string()));
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Search should match partial string");
        assert!(filtered[0].title.to_lowercase().contains("buy"));
    }

    // Test: Search filter - case insensitive
    #[test]
    fn test_filter_search_case_insensitive() {
        let mut state = AppState::new();
        state.add_todo("Buy groceries".to_string(), vec![], None);
        state.set_filter(Filter::Search("BUY".to_string()));
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Search should be case insensitive");
    }

    // Test: Search filter - tag search
    #[test]
    fn test_filter_search_in_tags() {
        let mut state = AppState::new();
        state.add_todo("Task one".to_string(), vec!["urgent".to_string()], None);
        state.add_todo("Task two".to_string(), vec!["work".to_string()], None);
        state.set_filter(Filter::Search("urgent".to_string()));
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Search should match tags");
    }

    // Test: Search filter - no match
    #[test]
    fn test_filter_search_no_match() {
        let mut state = AppState::new();
        state.add_todo("Buy groceries".to_string(), vec![], None);
        state.set_filter(Filter::Search("nonexistent".to_string()));
        let filtered = state.filtered_todos();
        assert!(filtered.is_empty(), "Search should return nothing when no match");
    }

    // Test: Very long text input - title
    #[test]
    fn test_very_long_title() {
        let long_title = "a".repeat(10000);
        let mut state = AppState::new();
        state.add_todo(long_title.clone(), vec![], None);
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Very long title should be accepted");
        assert_eq!(filtered[0].title.len(), 10000);
    }

    // Test: Very long text input - tags
    #[test]
    fn test_very_long_tags() {
        let long_tag = "a".repeat(1000);
        let mut state = AppState::new();
        state.add_todo("Test".to_string(), vec![long_tag.clone()], None);
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Very long tag should be accepted");
        assert_eq!(filtered[0].tags[0].len(), 1000);
    }

    // Test: Very long text input - search with long query
    #[test]
    fn test_very_long_search_query() {
        let long_query = "a".repeat(5000);
        let mut state = AppState::new();
        state.add_todo("Test todo".to_string(), vec![], None);
        state.set_filter(Filter::Search(long_query));
        let filtered = state.filtered_todos();
        // Long non-matching query should return empty
        assert!(filtered.is_empty(), "Long non-matching search should return nothing");
    }

    // Test: Very long text input - search with long matching query
    #[test]
    fn test_very_long_matching_search_query() {
        let long_query = "a".repeat(5000);
        let mut state = AppState::new();
        let long_title = "a".repeat(5000);
        state.add_todo(long_title, vec![], None);
        state.set_filter(Filter::Search(long_query));
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Long matching search should find the item");
    }

    // Test: Unicode text input
    #[test]
    fn test_unicode_title() {
        let unicode_title = "测试待办事项 🐱 你好世界";
        let mut state = AppState::new();
        state.add_todo(unicode_title.to_string(), vec![], None);
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Unicode title should be accepted");
        assert_eq!(filtered[0].title, unicode_title);
    }

    // Test: Unicode tags
    #[test]
    fn test_unicode_tags() {
        let unicode_tag = "工作";
        let mut state = AppState::new();
        state.add_todo("Test".to_string(), vec![unicode_tag.to_string()], None);
        state.set_filter(Filter::ByTag(unicode_tag.to_string()));
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Unicode tags should be accepted");
    }

    // Test: Special characters in title
    #[test]
    fn test_special_characters_title() {
        let special_title = "Task with <script>alert('xss')</script> & \"quotes\"";
        let mut state = AppState::new();
        state.add_todo(special_title.to_string(), vec![], None);
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Special characters should be accepted");
        assert_eq!(filtered[0].title, special_title);
    }

    // Test: Empty title
    #[test]
    fn test_empty_title() {
        let mut state = AppState::new();
        state.add_todo("".to_string(), vec![], None);
        let filtered = state.filtered_todos();
        // Empty title is technically allowed by the model
        assert_eq!(filtered.len(), 1, "Empty title should be accepted (handled by caller)");
    }

    // Test: Whitespace-only title
    #[test]
    fn test_whitespace_only_title() {
        let mut state = AppState::new();
        state.add_todo("   ".to_string(), vec![], None);
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Whitespace title should be accepted (handled by caller)");
    }

    // Test: Many tags
    #[test]
    fn test_many_tags() {
        let tags: Vec<String> = (0..100).map(|i| format!("tag{}", i)).collect();
        let mut state = AppState::new();
        state.add_todo("Test".to_string(), tags.clone(), None);
        let filtered = state.filtered_todos();
        assert_eq!(filtered.len(), 1, "Many tags should be accepted");
        assert_eq!(filtered[0].tags.len(), 100);
    }

    // Test: Duplicate tags
    #[test]
    fn test_duplicate_tags() {
        let mut todo = Todo::new(1, "Test".to_string());
        todo.add_tag("work".to_string());
        todo.add_tag("work".to_string());
        todo.add_tag("work".to_string());
        // add_tag should prevent duplicates
        assert_eq!(todo.tags.len(), 1, "Duplicate tags should not be added");
    }

    // Test: Selected index boundary - delete last item
    #[test]
    fn test_delete_last_item_updates_index() {
        let mut state = AppState::new();
        state.add_todo("Item 1".to_string(), vec![], None);
        state.add_todo("Item 2".to_string(), vec![], None);
        state.selected_index = 1; // Point to last item
        state.delete_todo();
        assert_eq!(state.todos.len(), 1);
        assert_eq!(state.selected_index, 0, "Index should be adjusted after deletion");
    }

    // Test: Selected index at zero - delete first item
    #[test]
    fn test_delete_first_item_keeps_index_at_zero() {
        let mut state = AppState::new();
        state.add_todo("Item 1".to_string(), vec![], None);
        state.add_todo("Item 2".to_string(), vec![], None);
        state.selected_index = 0;
        state.delete_todo();
        assert_eq!(state.todos.len(), 1);
        assert_eq!(state.selected_index, 0, "Index should stay at zero");
    }

    // Test: Move down at boundary
    #[test]
    fn test_move_down_at_boundary() {
        let mut state = AppState::new();
        state.add_todo("Item 1".to_string(), vec![], None);
        state.selected_index = 0;
        state.move_down();
        assert_eq!(state.selected_index, 0, "Should not move past last item");
    }

    // Test: Move up at boundary
    #[test]
    fn test_move_up_at_boundary() {
        let mut state = AppState::new();
        state.add_todo("Item 1".to_string(), vec![], None);
        state.selected_index = 0;
        state.move_up();
        assert_eq!(state.selected_index, 0, "Should not move before first item");
    }

    // Test: Move to bottom with empty list
    #[test]
    fn test_move_to_bottom_empty_list() {
        let mut state = AppState::new();
        state.move_to_bottom();
        assert_eq!(state.selected_index, 0, "Empty list should stay at 0");
    }

    // Test: Filter changes reset selected index
    #[test]
    fn test_filter_change_resets_index() {
        let mut state = AppState::new();
        state.add_todo("Item 1".to_string(), vec![], None);
        state.selected_index = 5;
        state.set_filter(Filter::Active);
        assert_eq!(state.selected_index, 0, "Filter change should reset index to 0");
    }

    // Test: get_all_tags returns tags sorted by frequency
    #[test]
    fn test_get_all_tags_sorted_by_frequency() {
        let mut state = AppState::new();
        state.add_todo("Task 1".to_string(), vec!["work".to_string()], None);
        state.add_todo("Task 2".to_string(), vec!["work".to_string()], None);
        state.add_todo("Task 3".to_string(), vec!["home".to_string()], None);

        let tags = state.get_all_tags();

        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0].0, "work"); // appears 2 times
        assert_eq!(tags[0].1, 2);
        assert_eq!(tags[1].0, "home"); // appears 1 time
        assert_eq!(tags[1].1, 1);
    }

    // Test: get_all_tags returns empty for no todos
    #[test]
    fn test_get_all_tags_empty() {
        let state = AppState::new();
        let tags = state.get_all_tags();
        assert!(tags.is_empty(), "Empty state should have no tags");
    }

    // Test: get_all_tags returns empty for todos without tags
    #[test]
    fn test_get_all_tags_no_tags_on_todos() {
        let mut state = AppState::new();
        state.add_todo("Task 1".to_string(), vec![], None);
        state.add_todo("Task 2".to_string(), vec![], None);

        let tags = state.get_all_tags();
        assert!(tags.is_empty(), "Todos without tags should return empty tag list");
    }

    // Test: get_all_tags handles duplicate tags across todos
    #[test]
    fn test_get_all_tags_duplicate_across_todos() {
        let mut state = AppState::new();
        state.add_todo("Task 1".to_string(), vec!["urgent".to_string(), "work".to_string()], None);
        state.add_todo("Task 2".to_string(), vec!["urgent".to_string()], None);
        state.add_todo("Task 3".to_string(), vec!["work".to_string()], None);

        let tags = state.get_all_tags();

        assert_eq!(tags.len(), 2);
        // urgent appears 2 times, work appears 2 times - alphabetical for tiebreak
        assert_eq!(tags[0].0, "urgent");
        assert_eq!(tags[0].1, 2);
        assert_eq!(tags[1].0, "work");
        assert_eq!(tags[1].1, 2);
    }
}