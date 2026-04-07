use crate::models::{AppState, Filter, Priority, ViewMode};
use crate::storage::JsonStore;
use crate::ui::theme::*;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Margin, Rect},
    style::{Modifier, Stylize, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
    Frame, Terminal,
};
use std::io;
use std::time::Duration;
use crossterm::event::{Event, KeyEvent, KeyCode, KeyModifiers};
use crossterm::terminal;
use crossterm::cursor;

pub struct TuiApp {
    state: AppState,
    store: JsonStore,
    input_buffer: String,
    message: Option<String>,
    dirty: bool,  // Track if there are unsaved changes
}

impl TuiApp {
    pub fn new(store: JsonStore) -> io::Result<Self> {
        let mut state = AppState::new();

        // Load existing todos
        let todos = store.load().unwrap_or_default();
        state.todos = todos;
        if let Some(max_id) = state.todos.iter().map(|t| t.id).max() {
            state.next_id = max_id + 1;
        }

        Ok(Self {
            state,
            store,
            input_buffer: String::new(),
            message: None,
            dirty: false,
        })
    }

    pub fn save(&self) -> io::Result<()> {
        self.store
            .save(&self.state.todos)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    fn render_list_panel(&self, frame: &mut Frame, area: Rect) {
        let filtered = self.state.sorted_filtered_todos();

        let items: Vec<ListItem> = filtered
            .iter()
            .enumerate()
            .map(|(i, todo)| {
                // Priority indicator
                let priority_mark = match todo.priority {
                    Priority::High => "🔴 ",
                    Priority::Medium => "🟡 ",
                    Priority::Low => "⚪ ",
                };

                let status = if todo.completed { "✓" } else { " " };
                let title = if todo.completed {
                    format!("{} {} {}", priority_mark, status, todo.title)
                } else {
                    format!("{} [{}] {}", priority_mark, todo.id, todo.title)
                };

                // Apply search highlighting if in search mode
                let title_owned = title.clone();
                let title_spans = if let Filter::Search(query) = &self.state.filter {
                    highlight_matches(&title_owned, query)
                } else {
                    vec![Span::raw(title_owned)]
                };

                let mut item = ListItem::new(Line::from(title_spans));
                if i == self.state.selected_index {
                    item = item.bg(selection());
                }
                if todo.completed {
                    item = item.fg(muted()).add_modifier(Modifier::CROSSED_OUT);
                }
                item
            })
            .collect();

        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).border_style(
                ratatui::style::Style::default().fg(border()),
            ))
            .style(theme());

        frame.render_widget(list, area);
    }

    fn render_detail_panel(&self, frame: &mut Frame, area: Rect) {
        let inner = area.inner(Margin::new(1, 1));

        if let Some(todo) = self.state.selected_todo() {
            let mut lines = vec![
                Line::from(vec!["DETAIL".bold()]),
                Line::from(""),
                Line::from(vec!["ID: ".bold(), Span::raw(todo.id.to_string())]),
                Line::from(vec!["Title: ".bold(), Span::raw(&todo.title)]),
                Line::from(vec!["Status: ".bold()]),
            ];

            let status_text = if todo.completed {
                Span::styled("Completed", theme().fg(completed()))
            } else {
                Span::raw("Active")
            };
            lines.push(Line::from(status_text));

            // Priority with indicator
            let priority_text = match todo.priority {
                Priority::High => "High 🔴",
                Priority::Medium => "Medium 🟡",
                Priority::Low => "Low ⚪",
            };
            lines.push(Line::from(vec!["Priority: ".bold(), Span::raw(priority_text)]));

            // Tags with colors
            if !todo.tags.is_empty() {
                let tags_line = todo.tags.iter()
                    .map(|tag| Span::styled(
                        format!("#{} ", tag),
                        Style::default().fg(tag_color(tag))
                    ))
                    .collect::<Vec<_>>();
                lines.push(Line::from(vec!["Tags: ".bold()]));
                lines.push(Line::from(tags_line));
            } else {
                lines.push(Line::from(vec!["Tags: ".bold(), Span::raw("none")]));
            }

            lines.push(Line::from(vec!["Created: ".bold(),
                Span::raw(todo.created_at.format("%Y-%m-%d %H:%M").to_string())]));
            lines.push(Line::from(vec!["Updated: ".bold(),
                Span::raw(todo.updated_at.format("%Y-%m-%d %H:%M").to_string())]));

            let detail = Paragraph::new(lines).style(theme());
            frame.render_widget(detail, inner);
        } else {
            let empty = Paragraph::new("No todo selected").style(theme().fg(muted()));
            frame.render_widget(empty, inner);
        }

        // Render border
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(ratatui::style::Style::default().fg(border()));
        frame.render_widget(block, area);
    }

    fn render_tag_cloud_panel(&self, frame: &mut Frame, area: Rect) {
        let tags = self.state.get_all_tags();

        let items: Vec<ListItem> = if tags.is_empty() {
            vec![ListItem::new(Line::from("No tags yet".fg(muted())))]
        } else {
            tags.iter()
                .enumerate()
                .map(|(i, (tag, count))| {
                    let label = format!("#{} ({})", tag, count);
                    let mut item = ListItem::new(Line::from(label));
                    if i == self.state.selected_index {
                        item = item.bg(selection()).add_modifier(Modifier::BOLD);
                    } else {
                        item = item.fg(accent());
                    }
                    item
                })
                .collect()
        };

        let list = List::new(items)
            .block(Block::default()
                .title("TAG CLOUD")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border())))
            .style(theme());

        frame.render_widget(list, area);
    }

    fn render_tag_cloud_narrow(&self, frame: &mut Frame, area: Rect) {
        let tags = self.state.get_all_tags();

        let items: Vec<ListItem> = if tags.is_empty() {
            vec![ListItem::new(Line::from("No tags yet".fg(muted())))]
        } else {
            tags.iter()
                .enumerate()
                .map(|(i, (tag, count))| {
                    let label = format!("#{} ({})", tag, count);
                    let mut item = ListItem::new(Line::from(label));
                    if i == self.state.selected_index {
                        item = item.bg(selection()).add_modifier(Modifier::BOLD);
                    } else {
                        item = item.fg(accent());
                    }
                    item
                })
                .collect()
        };

        let list = List::new(items)
            .block(Block::default()
                .title("TAGS")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border())))
            .style(theme());

        frame.render_widget(list, area);
    }

    fn render_status_bar(&self, frame: &mut Frame, area: Rect) {
        let filtered = self.state.sorted_filtered_todos();
        let status = format!(
            " Filter: {}  |  {}/{} items  |  j/k:↑↓  x:✓  e:edit  p:priority  n:new  d/D:delete  dd:instant  /:search  #:tags  t:tags  \\:clear  ::wq/:q!",
            self.state.filter.display_name(),
            self.state.selected_index + 1,
            filtered.len()
        );
        let bar = Paragraph::new(status).style(theme().fg(muted()));
        frame.render_widget(bar, area);

        // Show message if present (in the same status bar area, right-aligned)
        if let Some(ref msg) = self.message {
            let msg_widget = Paragraph::new(msg.as_str())
                .style(theme().fg(accent()).add_modifier(Modifier::BOLD));
            // Render message at right side of status bar
            let msg_width = msg.len() as u16;
            let msg_area = Rect::new(
                area.width.saturating_sub(msg_width + 1),
                area.y,
                msg_width,
                1,
            );
            frame.render_widget(msg_widget, msg_area);
        }
    }

    fn render_search_input(&self, frame: &mut Frame, area: Rect) {
        // Clear the area first to ensure opaque background
        frame.render_widget(Clear, area);

        let content = vec![Line::from(format!("/{}", self.input_buffer))];
        let input = Paragraph::new(content)
            .style(theme())
            .block(Block::default()
                .borders(Borders::ALL)
                .title("Search")
                .border_style(Style::default().fg(border()).bg(background()))
                .bg(background()));
        frame.render_widget(input, area);
    }

    fn render_new_todo_input(&self, frame: &mut Frame, area: Rect) {
        // Clear the area first to ensure opaque background
        frame.render_widget(Clear, area);

        let content = if self.input_buffer.is_empty() {
            vec![Line::from(vec![
                Span::raw("New: "),
                Span::styled("type here...", Style::default().fg(muted())),
            ])]
        } else {
            vec![Line::from(vec![
                Span::raw("New: "),
                Span::raw(self.input_buffer.as_str()),
            ])]
        };
        let input = Paragraph::new(content)
            .style(theme())
            .block(Block::default()
                .borders(Borders::ALL)
                .title("New Todo (Enter to save, Esc to cancel)")
                .border_style(Style::default().fg(border()).bg(background()))
                .bg(background()));
        frame.render_widget(input, area);
    }

    fn render_edit_input(&self, frame: &mut Frame, area: Rect) {
        // Clear the area first to ensure opaque background
        frame.render_widget(Clear, area);

        let content = if self.input_buffer.is_empty() {
            vec![Line::from(vec![
                Span::raw("Edit: "),
                Span::styled("type here...", Style::default().fg(muted())),
            ])]
        } else {
            vec![Line::from(vec![
                Span::raw("Edit: "),
                Span::raw(self.input_buffer.as_str()),
            ])]
        };
        let input = Paragraph::new(content)
            .style(theme())
            .block(Block::default()
                .borders(Borders::ALL)
                .title("Edit Todo (Enter to save, Esc to cancel)")
                .border_style(Style::default().fg(border()).bg(background()))
                .bg(background()));
        frame.render_widget(input, area);
    }

    fn render_colon_command(&self, frame: &mut Frame, area: Rect) {
        // Clear the area first to ensure opaque background
        frame.render_widget(Clear, area);

        let content = vec![Line::from(vec![
            Span::raw(":"),
            Span::raw(self.input_buffer.as_str()),
        ])];
        let input = Paragraph::new(content)
            .style(theme())
            .block(Block::default()
                .borders(Borders::ALL)
                .title("Command (:wq/:q!)")
                .border_style(Style::default().fg(accent()).bg(background()))
                .bg(background()));
        frame.render_widget(input, area);
    }

    fn render_delete_confirm(&self, frame: &mut Frame, area: Rect) {
        // Clear the area first to ensure opaque background
        frame.render_widget(Clear, area);

        let title = self.state.selected_todo()
            .map(|t| {
                // Use char_indices to safely slice Unicode strings
                let chars: Vec<char> = t.title.chars().collect();
                if chars.len() > 30 {
                    chars[..30].iter().collect::<String>() + "..."
                } else {
                    t.title.clone()
                }
            })
            .unwrap_or_else(|| "this todo".to_string());

        let confirm_text = format!("Delete '{}'? (y/Enter=n)", title);
        let input = Paragraph::new(confirm_text)
            .style(theme().fg(warning()))
            .block(Block::default()
                .borders(Borders::ALL)
                .title("Confirm Delete")
                .border_style(Style::default().fg(warning()).bg(background()))
                .bg(background()));
        frame.render_widget(input, area);
    }

    fn render_help(&self, frame: &mut Frame, area: Rect) {
        let help_text = r#"
HELP
====
j/k or ↑/↓ : Move selection
g           : Jump to top
G           : Jump to bottom
x           : Toggle completion
n           : New todo
e           : Edit selected
p           : Cycle priority
d           : Delete (confirm)
D           : Delete instantly
/           : Search
t           : Filter by tag
a           : Filter: All
c           : Filter: Completed
o           : Filter: Active
?           : Toggle help
Esc         : Clear/Back
q           : Quit
"#;

        // Center the help window
        let width = std::cmp::min(40, area.width - 4);
        let height = std::cmp::min(20, area.height - 4);
        let left = (area.width - width) / 2;
        let top = (area.height - height) / 2;
        let help_area = Rect::new(area.x + left, area.y + top, width, height);

        // Clear the area first to ensure opaque background
        frame.render_widget(Clear, help_area);

        let help = Paragraph::new(help_text.trim())
            .style(theme())
            .block(Block::default().borders(Borders::ALL).title("Help (Esc to close)").bg(background()));

        frame.render_widget(help, help_area);
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        match (&key, &self.state.view) {
            // List mode keys
            (KeyEvent { code: KeyCode::Char('q'), modifiers: KeyModifiers::NONE, .. }, ViewMode::List) => {
                self.state.view = ViewMode::ColonCommand;
                self.input_buffer.clear();
            }
            (KeyEvent { code: KeyCode::Char(':'), .. }, ViewMode::List) => {
                self.state.view = ViewMode::ColonCommand;
                self.input_buffer.clear();
            }
            (KeyEvent { code: KeyCode::Char('j'), .. }, ViewMode::List)
            | (KeyEvent { code: KeyCode::Down, .. }, ViewMode::List) => {
                let count = self.state.filtered_todos().len();
                if count == 0 {
                    // No items, stay at 0
                } else if self.state.selected_index >= count - 1 {
                    self.state.selected_index = 0; // Wrap to top
                } else {
                    self.state.selected_index += 1;
                }
            }
            (KeyEvent { code: KeyCode::Char('k'), .. }, ViewMode::List)
            | (KeyEvent { code: KeyCode::Up, .. }, ViewMode::List) => {
                let count = self.state.filtered_todos().len();
                if count == 0 {
                    // No items, stay at 0
                } else if self.state.selected_index == 0 {
                    self.state.selected_index = count - 1; // Wrap to bottom
                } else {
                    self.state.selected_index -= 1;
                }
            }
            (KeyEvent { code: KeyCode::Char('g'), modifiers: KeyModifiers::NONE, .. }, ViewMode::List) => {
                // First g pressed, wait for second g to confirm (vim gg)
                self.state.view = ViewMode::PendingG;
            }
            (KeyEvent { code: KeyCode::Char('G'), modifiers: KeyModifiers::SHIFT, .. }, ViewMode::List) => self.state.move_to_bottom(),
            (KeyEvent { code: KeyCode::Char('x'), .. }, ViewMode::List) => {
                let completed = self.state.selected_todo().map(|t| t.completed).unwrap_or(false);
                if let Some(todo) = self.state.selected_todo_mut() {
                    todo.toggle();
                }
                self.mark_dirty();
                self.message = Some(if completed {
                    "Todo marked as active".to_string()
                } else {
                    "Todo marked as completed".to_string()
                });
            }
            (KeyEvent { code: KeyCode::Char('n'), .. }, ViewMode::List) => {
                self.state.view = ViewMode::NewTodo;
                self.input_buffer.clear();
            }
            (KeyEvent { code: KeyCode::Char('e'), .. }, ViewMode::List) => {
                let title = self.state.selected_todo().map(|t| t.title.clone());
                if let Some(title) = title {
                    let edit_title = title.clone();
                    self.state.view = ViewMode::Edit(edit_title);
                    self.input_buffer = title;
                }
            }
            (KeyEvent { code: KeyCode::Char('p'), .. }, ViewMode::List) => {
                self.state.cycle_priority();
                self.mark_dirty();
                self.message = Some("Priority updated".to_string());
            }
            (KeyEvent { code: KeyCode::Char('d'), modifiers: KeyModifiers::NONE, .. }, ViewMode::List) => {
                // First d pressed, wait for second d to confirm (vim dd)
                self.state.view = ViewMode::PendingD;
            }
            (KeyEvent { code: KeyCode::Char('D'), .. }, ViewMode::List) => {
                if self.state.delete_todo() {
                    self.mark_dirty();
                    self.message = Some("Todo deleted".to_string());
                }
            }
            (KeyEvent { code: KeyCode::Char('/'), .. }, ViewMode::List) => {
                self.state.view = ViewMode::Search;
                self.input_buffer.clear();
            }
            (KeyEvent { code: KeyCode::Char('\\'), .. }, ViewMode::List) => {
                self.state.clear_filter();
            }
            (KeyEvent { code: KeyCode::Char('a'), .. }, ViewMode::List) => {
                self.state.set_filter(Filter::All);
            }
            (KeyEvent { code: KeyCode::Char('c'), .. }, ViewMode::List) => {
                self.state.set_filter(Filter::Completed);
            }
            (KeyEvent { code: KeyCode::Char('o'), .. }, ViewMode::List) => {
                self.state.set_filter(Filter::Active);
            }
            (KeyEvent { code: KeyCode::Char('t'), .. }, ViewMode::List) => {
                self.state.view = ViewMode::TagCloud;
                self.state.selected_index = 0;
            }
            (KeyEvent { code: KeyCode::Char('?'), .. }, ViewMode::List) => {
                self.state.view = ViewMode::Help;
            }

            // Search mode keys
            (KeyEvent { code: KeyCode::Char(c), .. }, ViewMode::Search) => {
                self.input_buffer.push(*c);
            }
            (KeyEvent { code: KeyCode::Backspace, .. }, ViewMode::Search) => {
                self.input_buffer.pop();
            }
            (KeyEvent { code: KeyCode::Enter, .. }, ViewMode::Search) => {
                if !self.input_buffer.is_empty() {
                    self.state.set_filter(Filter::Search(self.input_buffer.clone()));
                } else {
                    self.state.clear_filter();
                }
            }
            (KeyEvent { code: KeyCode::Esc, .. }, ViewMode::Search) => {
                self.state.clear_filter();
                self.input_buffer.clear();
            }

            // New todo mode keys
            (KeyEvent { code: KeyCode::Char(c), .. }, ViewMode::NewTodo) => {
                self.input_buffer.push(*c);
                // Show existing tags hint if user types #
                if self.input_buffer.contains('#') {
                    let tags = self.state.get_all_tags();
                    if tags.is_empty() {
                        self.message = Some("No tags yet. Create new: #tagname".to_string());
                    } else {
                        let tag_names: Vec<String> = tags.iter().map(|(name, _)| format!("#{}", name)).collect();
                        self.message = Some(format!("Tags: {}", tag_names.join(", ")));
                    }
                }
            }
            (KeyEvent { code: KeyCode::Backspace, .. }, ViewMode::NewTodo) => {
                self.input_buffer.pop();
            }
            (KeyEvent { code: KeyCode::Enter, .. }, ViewMode::NewTodo) => {
                if !self.input_buffer.trim().is_empty() {
                    let input = self.input_buffer.trim();
                    let (title, tags, priority) = parse_input_with_tags(input);
                    self.state.add_todo(title, tags, priority);
                    self.mark_dirty();
                    self.message = Some("Todo added".to_string());
                }
                self.state.view = ViewMode::List;
                self.input_buffer.clear();
            }
            (KeyEvent { code: KeyCode::Esc, .. }, ViewMode::NewTodo) => {
                self.state.view = ViewMode::List;
                self.input_buffer.clear();
            }

            // Edit mode keys
            (KeyEvent { code: KeyCode::Char(c), .. }, ViewMode::Edit(_)) => {
                self.input_buffer.push(*c);
            }
            (KeyEvent { code: KeyCode::Backspace, .. }, ViewMode::Edit(_)) => {
                self.input_buffer.pop();
            }
            (KeyEvent { code: KeyCode::Enter, .. }, ViewMode::Edit(_)) => {
                if !self.input_buffer.trim().is_empty() {
                    if let Some(todo) = self.state.selected_todo_mut() {
                        let input = self.input_buffer.trim();
                        let (title, tags, priority) = parse_input_with_tags(input);
                        todo.title = title;
                        todo.tags = tags;
                        if let Some(p) = priority {
                            todo.priority = p;
                        }
                        todo.updated_at = chrono::Utc::now();
                        self.mark_dirty();
                        self.message = Some("Todo updated".to_string());
                    }
                }
                self.state.view = ViewMode::List;
                self.input_buffer.clear();
            }
            (KeyEvent { code: KeyCode::Esc, .. }, ViewMode::Edit(_)) => {
                self.state.view = ViewMode::List;
                self.input_buffer.clear();
            }

            // Delete confirm mode keys
            (KeyEvent { code: KeyCode::Char('y'), .. }, ViewMode::DeleteConfirm)
            | (KeyEvent { code: KeyCode::Enter, .. }, ViewMode::DeleteConfirm) => {
                if self.state.delete_todo() {
                    self.mark_dirty();
                    self.message = Some("Todo deleted".to_string());
                }
                self.state.view = ViewMode::List;
            }
            (KeyEvent { code: KeyCode::Char('n'), .. }, ViewMode::DeleteConfirm) => {
                self.state.view = ViewMode::List;
            }

            // Help mode
            (KeyEvent { code: KeyCode::Esc, .. }, ViewMode::Help) => {
                self.state.view = ViewMode::List;
            }

            // TagCloud mode
            (KeyEvent { code: KeyCode::Esc, .. }, ViewMode::TagCloud) => {
                self.state.view = ViewMode::List;
            }
            (KeyEvent { code: KeyCode::Char('j'), .. }, ViewMode::TagCloud) | (KeyEvent { code: KeyCode::Down, .. }, ViewMode::TagCloud) => {
                let tag_count = self.state.get_all_tags().len();
                if self.state.selected_index < tag_count.saturating_sub(1) {
                    self.state.selected_index += 1;
                }
            }
            (KeyEvent { code: KeyCode::Char('k'), .. }, ViewMode::TagCloud) | (KeyEvent { code: KeyCode::Up, .. }, ViewMode::TagCloud) => {
                if self.state.selected_index > 0 {
                    self.state.selected_index -= 1;
                }
            }
            (KeyEvent { code: KeyCode::Enter, .. }, ViewMode::TagCloud) => {
                let tags = self.state.get_all_tags();
                if let Some((tag, _)) = tags.get(self.state.selected_index) {
                    self.state.set_filter(Filter::ByTag(tag.clone()));
                }
            }
            (KeyEvent { code: KeyCode::Char('\\'), .. }, ViewMode::TagCloud) => {
                self.state.clear_filter();
                self.state.view = ViewMode::List;
            }
            (KeyEvent { code: KeyCode::Char('g'), .. }, ViewMode::TagCloud) => {
                self.state.selected_index = 0;
            }
            (KeyEvent { code: KeyCode::Char('G'), .. }, ViewMode::TagCloud) => {
                let tag_count = self.state.get_all_tags().len();
                if tag_count > 0 {
                    self.state.selected_index = tag_count - 1;
                }
            }

            // PendingG: waiting for second 'g' (vim gg)
            (KeyEvent { code: KeyCode::Char('g'), modifiers: KeyModifiers::NONE, .. }, ViewMode::PendingG) => {
                self.state.move_to_top();
                self.state.view = ViewMode::List;
            }
            (KeyEvent { code: KeyCode::Esc, .. }, ViewMode::PendingG) => {
                self.state.view = ViewMode::List;
            }

            // PendingD: waiting for second 'd' (vim dd - delete without confirm)
            (KeyEvent { code: KeyCode::Char('d'), modifiers: KeyModifiers::NONE, .. }, ViewMode::PendingD) => {
                if self.state.delete_todo() {
                    self.mark_dirty();
                    self.message = Some("Todo deleted".to_string());
                }
                self.state.view = ViewMode::List;
            }
            (KeyEvent { code: KeyCode::Esc, .. }, ViewMode::PendingD) => {
                self.state.view = ViewMode::List;
            }

            // ColonCommand mode: vim-style :wq, :q!
            (KeyEvent { code: KeyCode::Char(c), .. }, ViewMode::ColonCommand) => {
                self.input_buffer.push(*c);
            }
            (KeyEvent { code: KeyCode::Backspace, .. }, ViewMode::ColonCommand) => {
                self.input_buffer.pop();
            }
            (KeyEvent { code: KeyCode::Enter, .. }, ViewMode::ColonCommand) => {
                let cmd = self.input_buffer.trim();
                match cmd {
                    "wq" | "w" => {
                        // Only save if there are changes
                        if self.dirty {
                            self.save().ok();
                        }
                        return true;
                    }
                    "q" | "q!" => {
                        // Don't save, just quit
                        return true;
                    }
                    _ => {
                        self.message = Some("Unknown command. Use :wq, :w, :q or :q!".to_string());
                        self.state.view = ViewMode::List;
                    }
                }
                self.input_buffer.clear();
            }
            (KeyEvent { code: KeyCode::Esc, .. }, ViewMode::ColonCommand) => {
                self.state.view = ViewMode::List;
                self.input_buffer.clear();
            }

            // Global Escape
            (KeyEvent { code: KeyCode::Esc, .. }, _) => {
                self.state.view = ViewMode::List;
                self.state.clear_filter();
                self.input_buffer.clear();
            }

            _ => {}
        }
        false
    }

    pub fn run(mut self) -> io::Result<()> {
        // Enable raw mode for proper terminal input handling
        terminal::enable_raw_mode().map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

        let backend = CrosstermBackend::new(io::stdout());
        let mut terminal = Terminal::new(backend)?;

        // Ensure we restore terminal state on exit
        struct Cleanup;
        impl Drop for Cleanup {
            fn drop(&mut self) {
                // Show cursor and move to beginning
                let _ = crossterm::execute!(io::stdout(), cursor::Show, cursor::MoveTo(0, 0));
                let _ = terminal::disable_raw_mode();
            }
        }
        let _cleanup = Cleanup;

        terminal.clear()?;

        loop {
            terminal.draw(|f| {
                let chunks = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(1),
                        Constraint::Min(0),
                        Constraint::Length(1),
                    ])
                    .split(f.area());

                // Header
                let header = Paragraph::new("TODO").bold().style(theme());
                f.render_widget(header, chunks[0]);

                // Main content
                match self.state.view {
                    ViewMode::List | ViewMode::Search | ViewMode::NewTodo | ViewMode::Edit(_) | ViewMode::DeleteConfirm | ViewMode::PendingG | ViewMode::PendingD | ViewMode::ColonCommand => {
                        let main_chunks = Layout::default()
                            .direction(Direction::Horizontal)
                            .constraints([
                                Constraint::Percentage(40),
                                Constraint::Percentage(60),
                            ])
                            .split(chunks[1]);
                        self.render_list_panel(f, main_chunks[0]);
                        self.render_detail_panel(f, main_chunks[1]);
                    }
                    ViewMode::Help => {
                        let main_chunks = Layout::default()
                            .direction(Direction::Horizontal)
                            .constraints([
                                Constraint::Percentage(40),
                                Constraint::Percentage(60),
                            ])
                            .split(chunks[1]);
                        self.render_list_panel(f, main_chunks[0]);
                        self.render_detail_panel(f, main_chunks[1]);
                    }
                    ViewMode::TagCloud => {
                        let width = f.area().width;
                        if width < 80 {
                            // Narrow terminal: show tags inline in list panel area
                            self.render_tag_cloud_narrow(f, chunks[1]);
                        } else {
                            let main_chunks = Layout::default()
                                .direction(Direction::Horizontal)
                                .constraints([
                                    Constraint::Percentage(40),
                                    Constraint::Percentage(60),
                                ])
                                .split(chunks[1]);
                            self.render_list_panel(f, main_chunks[0]);
                            self.render_tag_cloud_panel(f, main_chunks[1]);
                        }
                    }
                }

                // Overlays - use centered layout for better visibility
                let overlay_height = 5; // Taller to fully cover underlying content
                if matches!(self.state.view, ViewMode::Search) {
                    let search_area = Rect::new(
                        chunks[1].x + 1,
                        chunks[1].y + 1,
                        chunks[1].width - 2,
                        overlay_height,
                    );
                    self.render_search_input(f, search_area);
                }
                if matches!(self.state.view, ViewMode::NewTodo) {
                    let input_area = Rect::new(
                        chunks[1].x + 1,
                        chunks[1].y + 1,
                        chunks[1].width - 2,
                        overlay_height,
                    );
                    self.render_new_todo_input(f, input_area);
                }
                if matches!(self.state.view, ViewMode::Edit(_)) {
                    let input_area = Rect::new(
                        chunks[1].x + 1,
                        chunks[1].y + 1,
                        chunks[1].width - 2,
                        overlay_height,
                    );
                    self.render_edit_input(f, input_area);
                }
                if matches!(self.state.view, ViewMode::DeleteConfirm) {
                    let confirm_area = Rect::new(
                        chunks[1].x + 1,
                        chunks[1].y + 1,
                        chunks[1].width - 2,
                        3,
                    );
                    self.render_delete_confirm(f, confirm_area);
                }
                if matches!(self.state.view, ViewMode::ColonCommand) {
                    let input_area = Rect::new(
                        chunks[1].x + 1,
                        chunks[1].y + 1,
                        chunks[1].width - 2,
                        3,
                    );
                    self.render_colon_command(f, input_area);
                }
                if matches!(self.state.view, ViewMode::Help) {
                    self.render_help(f, chunks[1]);
                }

                // Render cursor for input modes
                let cursor_enabled = matches!(self.state.view, ViewMode::Search | ViewMode::NewTodo | ViewMode::Edit(_) | ViewMode::ColonCommand);
                if cursor_enabled {
                    // Calculate display width: CJK chars take 2 columns, others take 1
                    let display_width: u16 = self.input_buffer.chars()
                        .map(|c| {
                            if c.is_ascii() { 1 } else { 2 }
                        })
                        .sum();
                    let (cursor_x, cursor_y) = match self.state.view {
                        // Input box is at (chunks[1].x + 1, chunks[1].y + 1)
                        // Block has border, so inner content starts at x+1, y+1 inside the box
                        ViewMode::Search => (chunks[1].x + 3 + display_width, chunks[1].y + 2),
                        ViewMode::NewTodo => (chunks[1].x + 7 + display_width, chunks[1].y + 2),
                        ViewMode::Edit(_) => (chunks[1].x + 8 + display_width, chunks[1].y + 2),
                        ViewMode::ColonCommand => (chunks[1].x + 2 + display_width, chunks[1].y + 2),
                        _ => (0, 0),
                    };
                    f.set_cursor_position((cursor_x, cursor_y));
                }

                self.render_status_bar(f, chunks[2]);
            })?;

            // Read input
            if crossterm::event::poll(Duration::from_millis(50)).unwrap_or(false) {
                if let Ok(Event::Key(key)) = crossterm::event::read() {
                    if self.handle_key(key) {
                        break;
                    }
                }
            }
        }

        Ok(())
    }
}

fn parse_input_with_tags(input: &str) -> (String, Vec<String>, Option<Priority>) {
    let mut tags = Vec::new();
    let mut title_parts = Vec::new();
    let mut priority = None;

    for word in input.split_whitespace() {
        if word.starts_with('#') && word.len() > 1 {
            tags.push(word[1..].to_string());
        } else if word.starts_with('!') && word.len() > 1 {
            let p = word[1..].to_lowercase();
            priority = match p.as_str() {
                "high" => Some(Priority::High),
                "medium" | "med" => Some(Priority::Medium),
                "low" => Some(Priority::Low),
                _ => priority,
            };
        } else {
            title_parts.push(word);
        }
    }

    (title_parts.join(" "), tags, priority)
}

fn highlight_matches(title: &str, query: &str) -> Vec<Span<'static>> {
    if query.is_empty() {
        return vec![Span::raw(title.to_string())];
    }

    let title_lower = title.to_lowercase();
    let query_lower = query.to_lowercase();

    if let Some(pos) = title_lower.find(&query_lower) {
        let mut spans = Vec::new();
        // Before match
        if pos > 0 {
            spans.push(Span::raw(title[..pos].to_string()));
        }
        // Matched portion (highlighted with bold + accent color)
        spans.push(Span::styled(
            title[pos..pos + query.len()].to_string(),
            Style::default().add_modifier(Modifier::BOLD).fg(accent()),
        ));
        // After match
        if pos + query.len() < title.len() {
            spans.push(Span::raw(title[pos + query.len()..].to_string()));
        }
        spans
    } else {
        vec![Span::raw(title.to_string())]
    }
}

pub fn run_tui() -> io::Result<()> {
    let store = JsonStore::new();
    let app = TuiApp::new(store)?;
    app.run()
}