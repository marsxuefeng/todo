use ratatui::prelude::*;
use ratatui::style::Color;

// Dark theme colors (Catppuccin Mocha)
const DARK_BACKGROUND: Color = Color::Rgb(30, 30, 46);    // #1e1e2e
const DARK_FOREGROUND: Color = Color::Rgb(205, 214, 244); // #cdd6f4
const DARK_SELECTION: Color = Color::Rgb(69, 71, 90);     // #45475a
const DARK_ACCENT: Color = Color::Rgb(137, 180, 250);     // #89b4fa
const DARK_COMPLETED: Color = Color::Rgb(166, 227, 161);  // #a6e3a1
const DARK_WARNING: Color = Color::Rgb(249, 226, 175);    // #f9e2af
const DARK_MUTED: Color = Color::Rgb(108, 112, 134);      // #6c7086
const DARK_BORDER: Color = Color::Rgb(49, 50, 68);        // #313244

// Light theme colors (Catppuccin Latte)
const LIGHT_BACKGROUND: Color = Color::Rgb(239, 241, 245); // #eff1f5
const LIGHT_FOREGROUND: Color = Color::Rgb(76, 79, 105);   // #4c4f69
const LIGHT_SELECTION: Color = Color::Rgb(186, 194, 222);  // #bac2de
const LIGHT_ACCENT: Color = Color::Rgb(101, 116, 205);     // #7287fd
const LIGHT_COMPLETED: Color = Color::Rgb(64, 118, 61);    // #40a02b
const LIGHT_WARNING: Color = Color::Rgb(191, 136, 79);     // #df8e1d
const LIGHT_MUTED: Color = Color::Rgb(134, 141, 165);     // #8c8fa1
const LIGHT_BORDER: Color = Color::Rgb(198, 204, 227);    // #ccd0da

pub struct Theme {
    pub background: Color,
    pub foreground: Color,
    pub selection: Color,
    pub accent: Color,
    pub completed: Color,
    pub warning: Color,
    pub muted: Color,
    pub border: Color,
}

impl Theme {
    fn dark() -> Self {
        Theme {
            background: DARK_BACKGROUND,
            foreground: DARK_FOREGROUND,
            selection: DARK_SELECTION,
            accent: DARK_ACCENT,
            completed: DARK_COMPLETED,
            warning: DARK_WARNING,
            muted: DARK_MUTED,
            border: DARK_BORDER,
        }
    }

    fn light() -> Self {
        Theme {
            background: LIGHT_BACKGROUND,
            foreground: LIGHT_FOREGROUND,
            selection: LIGHT_SELECTION,
            accent: LIGHT_ACCENT,
            completed: LIGHT_COMPLETED,
            warning: LIGHT_WARNING,
            muted: LIGHT_MUTED,
            border: LIGHT_BORDER,
        }
    }
}

/// Detect if terminal is in dark mode
fn is_dark_mode() -> bool {
    // Check COLORFGBG environment variable (set by most terminals)
    // Format: "12;7" where second number is background brightness (0-15, 7=light, >7=dark)
    if let Ok(colorfgbg) = std::env::var("COLORFGBG") {
        if let Some(bg_val) = colorfgbg.split(';').nth(1) {
            if let Ok(bg) = bg_val.parse::<i32>() {
                return bg <= 7; // Values 0-7 are dark backgrounds
            }
        }
    }

    // Fallback: check LSCOLORS (macOS ls colors)
    if let Ok(lscolors) = std::env::var("LSCOLORS") {
        // First character: directory - uppercase = dark bg
        if !lscolors.is_empty() {
            let first = lscolors.chars().next().unwrap_or(' ');
            // If first char is uppercase, likely dark background
            if first.is_uppercase() {
                return true;
            }
        }
    }

    // Default to dark mode
    false
}

/// Get current theme based on system preference
pub fn get_theme() -> Theme {
    if is_dark_mode() {
        Theme::dark()
    } else {
        Theme::light()
    }
}

// Export colors for use in app (dynamic based on theme)
pub const TAG_COLORS: &[Color] = &[
    Color::Green,
    Color::Yellow,
    Color::Cyan,
    Color::Magenta,
    Color::LightBlue,
    Color::LightGreen,
    Color::LightYellow,
    Color::LightMagenta,
];

pub fn tag_color(tag: &str) -> Color {
    let hash = tag.bytes().fold(0u32, |acc, b| acc.wrapping_add(b as u32));
    TAG_COLORS[(hash as usize) % TAG_COLORS.len()]
}

// Dynamic color getters
pub fn background() -> Color { get_theme().background }
pub fn foreground() -> Color { get_theme().foreground }
pub fn selection() -> Color { get_theme().selection }
pub fn accent() -> Color { get_theme().accent }
pub fn completed() -> Color { get_theme().completed }
pub fn warning() -> Color { get_theme().warning }
pub fn muted() -> Color { get_theme().muted }
pub fn border() -> Color { get_theme().border }
pub fn tag_bg() -> Color { get_theme().selection }  // Use selection as tag background

// Legacy constants for backward compatibility (deprecated - use functions above)
#[deprecated(since = "0.2.0", note = "Use functions like background(), accent() instead")]
pub const BACKGROUND: Color = Color::Rgb(30, 30, 46);
#[deprecated]
pub const FOREGROUND: Color = Color::Rgb(205, 214, 244);
#[deprecated]
pub const SELECTION: Color = Color::Rgb(69, 71, 90);
#[deprecated]
pub const ACCENT: Color = Color::Rgb(137, 180, 250);
#[deprecated]
pub const COMPLETED: Color = Color::Rgb(166, 227, 161);
#[deprecated]
pub const WARNING: Color = Color::Rgb(249, 226, 175);
#[deprecated]
pub const MUTED: Color = Color::Rgb(108, 112, 134);
#[deprecated]
pub const BORDER: Color = Color::Rgb(49, 50, 68);
#[deprecated]
pub const TAG_BG: Color = Color::Rgb(69, 71, 90);

pub fn theme() -> Style {
    // Use terminal's default colors which follow system theme
    Style::default()
        .bg(Color::Reset)
        .fg(Color::Reset)
}

pub fn title_style() -> Style {
    theme().add_modifier(Modifier::BOLD)
}

pub fn completed_style() -> Style {
    theme().fg(muted()).add_modifier(Modifier::CROSSED_OUT)
}

pub fn accent_style() -> Style {
    theme().fg(accent())
}

pub fn tag_style() -> Style {
    theme().bg(tag_bg()).fg(accent())
}