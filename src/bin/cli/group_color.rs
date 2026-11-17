use std::hash::{DefaultHasher, Hash, Hasher};

use crossterm::style::Color;

const COLORS: [Color; 6] = [
    Color::Cyan,
    Color::Blue,
    Color::Yellow,
    Color::Magenta,
    Color::Green,
    Color::Red,
];

/// Color for a group, from its name, so it stays the same between scans.
pub fn group_color(name: &str) -> Color {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    COLORS[hasher.finish() as usize % COLORS.len()]
}
