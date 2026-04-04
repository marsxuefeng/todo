use ratatui::prelude::*;
use ratatui::style::Color;

pub const BACKGROUND: Color = Color::Rgb(30, 30, 46);    // #1e1e2e
pub const FOREGROUND: Color = Color::Rgb(205, 214, 244); // #cdd6f4
pub const SELECTION: Color = Color::Rgb(69, 71, 90);     // #45475a
pub const ACCENT: Color = Color::Rgb(137, 180, 250);     // #89b4fa
pub const COMPLETED: Color = Color::Rgb(166, 227, 161);  // #a6e3a1
pub const WARNING: Color = Color::Rgb(249, 226, 175);    // #f9e2af
pub const MUTED: Color = Color::Rgb(108, 112, 134);      // #6c7086
pub const BORDER: Color = Color::Rgb(49, 50, 68);        // #313244
pub const TAG_BG: Color = Color::Rgb(69, 71, 90);        // #45475a

pub fn theme() -> Style {
    Style::default()
        .bg(BACKGROUND)
        .fg(FOREGROUND)
}

pub fn title_style() -> Style {
    theme().add_modifier(Modifier::BOLD)
}

pub fn completed_style() -> Style {
    theme().fg(MUTED).add_modifier(Modifier::CROSSED_OUT)
}

pub fn accent_style() -> Style {
    theme().fg(ACCENT)
}

pub fn tag_style() -> Style {
    theme().bg(TAG_BG).fg(ACCENT)
}