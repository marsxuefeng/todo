# Architecture: Todo TUI

## Overview

A fast, keyboard-driven TUI todo tool built with Rust. Targets developers and sysadmins who live in the terminal.

## Tech Stack

| Component | Technology |
|-----------|------------|
| TUI Framework | ratatui 0.28 |
| Terminal I/O | crossterm 0.28 |
| CLI Parsing | clap 4.5 (derive) |
| Serialization | serde + serde_json |
| Error Handling | thiserror + anyhow |
| Time | chrono 0.4 |

## Module Structure

```
src/
├── main.rs              # Entry point, CLI + TUI dispatcher
├── lib.rs               # Library root, re-exports
├── models/
│   ├── mod.rs
│   ├── todo.rs          # Todo struct with tags
│   └── app_state.rs     # Application state (todos, filter, mode)
├── commands/
│   ├── mod.rs
│   ├── add.rs           # Add todo
│   ├── done.rs          # Mark complete
│   ├── delete.rs        # Delete todo
│   ├── edit.rs          # Edit todo
│   └── tag.rs           # Tag management
├── storage/
│   ├── mod.rs
│   └── json_store.rs    # JSON file read/write
├── ui/
│   ├── mod.rs
│   ├── app.rs           # Main TUI app (ratatui Frame)
│   ├── views/
│   │   ├── mod.rs
│   │   ├── list.rs      # Todo list view
│   │   ├── detail.rs    # Detail/edit view
│   │   ├── search.rs    # Search input view
│   │   └── help.rs      # Help overlay
│   ├── components/
│   │   ├── mod.rs
│   │   ├── status_bar.rs
│   │   └── todo_item.rs
│   └── theme.rs         # Color scheme
├── input/
│   ├── mod.rs
│   └── quick_add.rs     # CLI one-line add: "todo add 'task #tag'"
├── error.rs             # Custom error types
└── config.rs            # Config paths, defaults
```

## Data Flow

```
┌─────────────────────────────────────────────────────────────────┐
│                         Entry Point                              │
│                    (main.rs / CLI args)                          │
└─────────────────────┬───────────────────────────────────────────┘
                      │
        ┌─────────────┴─────────────┐
        ▼                           ▼
┌───────────────┐          ┌───────────────┐
│  CLI Mode     │          │  TUI Mode     │
│  (quick-add)  │          │  (interactive)│
└───────┬───────┘          └───────┬───────┘
        │                          │
        ▼                          ▼
┌─────────────────────────────────────────────────────────────────┐
│                      storage/json_store.rs                      │
│                    (read/write ~/.todo.json)                     │
└─────────────────────────────────────────────────────────────────┘
```

## Models

### Todo

```rust
struct Todo {
    id: u32,
    title: String,
    completed: bool,
    tags: Vec<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}
```

### AppState

```rust
struct AppState {
    todos: Vec<Todo>,
    filter: Filter,
    view: ViewMode,
}

enum Filter {
    All,
    Active,
    Completed,
    ByTag(String),
    Search(String),
}

enum ViewMode {
    List,
    Edit(usize),
    Search,
    Help,
}
```

## Keybindings (Helix-style)

| Action | Key | Notes |
|--------|-----|-------|
| Move up | `k` / `Up` | |
| Move down | `j` / `Down` | |
| Move to top | `g` | |
| Move to bottom | `G` | |
| Enter edit mode | `i` | |
| Save / confirm | `Enter` | |
| Cancel / back | `Esc` | |
| Delete | `d` then `d` | Helm-style double-key |
| Toggle complete | `x` | |
| New todo | `n` | |
| Search | `/` | |
| Quit | `q` | |

## Storage

- **Path:** `~/.todo.json` (cross-platform via `dirs::home_dir()`)
- **Format:** JSON array of Todo objects
- **Safety:** Atomic writes (write to temp file, then rename)

## Quick Add Syntax

```
"task description #tag1 #tag2"
```

- Text before first `#` is the title
- Each `#tag` becomes a tag
- Example: `todo add "Buy milk #groceries #urgent"` creates a todo titled "Buy milk" with tags ["groceries", "urgent"]

## Error Types

```rust
enum Error {
    Io(#[from] std::io::Error),
    Json(#[from] serde_json::Error),
    NotFound(u32),
    InvalidInput(String),
}
```

## Implementation Phases

1. **Core Data Model** — Todo struct, JsonStore, error types
2. **CLI Layer** — clap subcommands: add, list, done, rm, tag
3. **Basic TUI Skeleton** — ratatui setup, quit handling
4. **List View** — Display todos, navigation, selection
5. **CRUD Operations** — Add, edit, delete, toggle
6. **Tags** — Tag input, filter by tag
7. **Search** — Search input, live filter
8. **Polish** — Theme, help overlay, status bar

## Testing Strategy

- Unit tests for `Todo` methods
- Unit tests for `JsonStore` load/save
- Unit tests for `quick_add` parsing
- Integration tests for CLI commands

## Distribution

- **Cargo:** Publish to crates.io (`cargo install todo-tui`)
- **Homebrew:** Tap formula (future)
- **GitHub Releases:** Pre-built binaries (future)

## TUI Layout

### Split-Pane Layout

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  TODO                                                                        │
├────────────────────────────────────────────────────┬────────────────────────┤
│                                                    │                        │
│  [1] ★ Buy groceries                               │  DETAIL                │
│  [2]   Fix bug in auth module          #dev        │  ─────────────────────│
│  [3] ✓ Review PR #42                   #review     │  ID:        1          │
│                                                    │  Title:     Buy ...    │
│                                                    │  Status:    Active     │
│                                                    │  Tags:      groceries  │
│                                                    │  Created:   2h ago     │
│                                                    │                        │
├────────────────────────────────────────────────────┤                        │
│  Filter: All  |  3 items  |  j/k:↑↓  x:✓ n:new /:🔍  q:quit                   │
└────────────────────────────────────────────────────┴────────────────────────┘
```

### Layout Regions

| Region | Height | Content |
|--------|--------|---------|
| Header | 1 line | App title "TODO" |
| List Panel | flex | Todo list (40% width) |
| Detail Panel | flex | Selected todo preview (60% width) |
| Status Bar | 1 line | Filter, count, key hints |

### Color Palette (ANSI 256 compatible)

| Purpose | Hex | Index | RGB |
|---------|-----|-------|-----|
| Background | #1e1e2e | 23 | (30, 30, 46) |
| Foreground | #cdd6f4 | 223 | (205, 214, 244) |
| Selection | #45475a | 59 | (69, 71, 90) |
| Accent | #89b4fa | 75 | (137, 180, 250) |
| Success | #a6e3a1 | 142 | (166, 227, 161) |
| Warning | #f9e2af | 229 | (249, 226, 175) |
| Muted | #6c7086 | 67 | (108, 112, 134) |
| Border | #313244 | 52 | (49, 50, 68) |
| Tag BG | #45475a | 59 | (69, 71, 90) |

### Ratatui Theme

```rust
use ratatui::prelude::*;

pub const THEME: Style = Style::default()
    .bg(Color::Rgb(30, 30, 46))
    .fg(Color::Rgb(205, 214, 244))
    .add_modifier(Modifier::BOLD);

pub const ACCENT: Color = Color::Rgb(137, 180, 250);
pub const COMPLETED: Color = Color::Rgb(166, 227, 161);
pub const MUTED: Color = Color::Rgb(108, 112, 134);
pub const BORDER: Color = Color::Rgb(49, 50, 68);
```

### Responsive Behavior

| Terminal Width | Layout |
|----------------|--------|
| < 80 cols | List only (detail hidden) |
| 80-120 cols | 40% / 60% split |
| > 120 cols | 35% / 65% split |

```rust
fn layout_proportions(width: u16) -> (u16, u16) {
    match width {
        w if w < 80 => (100, 0),
        w if w < 120 => (40, 60),
        _ => (35, 65),
    }
}
```

## Dependencies

```toml
[dependencies]
clap = { version = "4.5", features = ["derive"] }
ratatui = "0.28"
crossterm = "0.28"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
thiserror = "1.0"
anyhow = "1.0"
chrono = { version = "0.4", features = ["serde"] }

[dev-dependencies]
tempfile = "3.10"
```