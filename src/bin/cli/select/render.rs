use std::io::{self, Write};

use crossterm::style::{Print, Stylize};
use crossterm::terminal::{Clear, ClearType};
use crossterm::{cursor::MoveTo, queue};
use freq_storage_cleanup::listing::format_size;
use freq_storage_cleanup::scan::DiskSpace;

use super::state::{Row, SelectState};
use crate::group_color::group_color;
use crate::truncate::truncate;

const BAR_WIDTH: usize = 20;
/// Snapshots are Time Machine, so the `s` key exists only on macOS.
const HELP: &str = if cfg!(target_os = "macos") {
    "↑↓ move · space toggle · a all · n none · h hide 0 B · s snapshots only · enter review · q quit"
} else {
    "↑↓ move · space toggle · a all · n none · h hide 0 B · enter review · q quit"
};

fn bar(fraction: f64) -> String {
    let filled = ((fraction * BAR_WIDTH as f64).round() as usize).clamp(1, BAR_WIDTH);
    format!("{}{}", "█".repeat(filled), "░".repeat(BAR_WIDTH - filled))
}

impl SelectState {
    /// Rows that fit between the 2 header and 2 footer lines.
    pub fn list_height(term_height: u16) -> usize {
        (term_height as usize).saturating_sub(4).max(1)
    }

    pub fn render(&mut self, disk: Option<DiskSpace>, (width, height): (u16, u16)) -> io::Result<()> {
        let width = width as usize;
        let list_height = Self::list_height(height);
        self.scroll_into_view(list_height);
        let mut out = io::stdout();
        queue!(out, Clear(ClearType::All))?;

        let selected = self.selected_size();
        let summary = match disk {
            Some(d) => format!(
                "Free {} of {}  ·  Selected {}  ·  Free after ≈ {}",
                format_size(d.free),
                format_size(d.total),
                format_size(selected),
                format_size(d.free + selected)
            ),
            None => format!("Selected {}", format_size(selected)),
        };
        queue!(out, MoveTo(0, 0), Print(truncate(&summary, width).bold()))?;

        let max = self.items.iter().map(|i| i.size).max().unwrap_or(1).max(1);
        let label_width = self
            .rows
            .iter()
            .filter_map(|r| match r {
                Row::Item(i) => Some(self.items[*i].label.chars().count()),
                Row::Header { .. } => None,
            })
            .max()
            .unwrap_or(0)
            .min(width.saturating_sub(BAR_WIDTH + 22));

        let mut color = crossterm::style::Color::Reset;
        // The group color of the first visible row, in case its header is scrolled away.
        for row in self.rows[..self.offset].iter().rev() {
            if let Row::Header { name, .. } = row {
                color = group_color(name);
                break;
            }
        }

        for (line, row) in self.rows.iter().enumerate().skip(self.offset).take(list_height) {
            let y = (line - self.offset + 2) as u16;
            queue!(out, MoveTo(0, y))?;
            match row {
                Row::Header { name, size } => {
                    color = group_color(name);
                    let text = format!("{name}  {}", format_size(*size));
                    queue!(
                        out,
                        Print("● ".with(color)),
                        Print(truncate(&text, width.saturating_sub(2)).bold())
                    )?;
                }
                Row::Item(i) => {
                    let item = &self.items[*i];
                    let mark = match (item.keep_reason.is_some(), item.selected) {
                        (true, _) => "[-]",
                        (false, true) => "[x]",
                        (false, false) => "[ ]",
                    };
                    let label = format!("{:<label_width$}", truncate(&item.label, label_width));
                    let text = format!("  {mark} {label}  {:>9}  ", format_size(item.size));
                    let fill = bar(item.size as f64 / max as f64);
                    let focused = line == self.cursor;
                    let text = if focused { text.reverse() } else { text.stylize() };
                    if item.keep_reason.is_some() {
                        queue!(out, Print(text.dim()), Print(fill.dim()))?;
                    } else if item.selected {
                        queue!(out, Print(text), Print(fill.with(color)))?;
                    } else {
                        queue!(out, Print(text), Print(fill.with(color).dim()))?;
                    }
                }
            }
        }

        let detail = match self.current().map(|i| &self.items[i]) {
            Some(item) => {
                let first = item.paths.first().map(|p| p.display().to_string()).unwrap_or_default();
                let more = match item.paths.len() {
                    0 | 1 => String::new(),
                    n => format!("  (+{} more)", n - 1),
                };
                match item.keep_reason {
                    Some(reason) => format!("Kept: {reason}  {first}{more}"),
                    None => format!("{first}{more}"),
                }
            }
            None => "Nothing to clean.".to_owned(),
        };
        let hide = if self.hide_empty { "on" } else { "off" };
        let help = HELP.replace("hide 0 B", &format!("hide 0 B [{hide}]"));
        queue!(
            out,
            MoveTo(0, height.saturating_sub(2)),
            Print(truncate(&detail, width).dim()),
            MoveTo(0, height.saturating_sub(1)),
            Print(truncate(&help, width).dim()),
        )?;
        out.flush()
    }
}
