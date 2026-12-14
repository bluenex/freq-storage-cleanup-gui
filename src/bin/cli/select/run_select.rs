use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute};
use freq_storage_cleanup::scan::DiskSpace;

use super::state::SelectState;

pub enum Choice {
    Review,
    SnapshotsOnly,
    Quit,
}

/// Restores the terminal when the checklist ends, also on an early return.
struct RawScreen;

impl RawScreen {
    fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen, cursor::Hide)?;
        Ok(Self)
    }
}

impl Drop for RawScreen {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), cursor::Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

/// The arrow-key checklist. Returns when you review, skip to snapshots, or quit.
pub fn run_select(state: &mut SelectState, disk: Option<DiskSpace>) -> io::Result<Choice> {
    let _screen = RawScreen::enter()?;
    loop {
        let size = terminal::size()?;
        state.render(disk, size)?;
        let page = SelectState::list_height(size.1) as isize;

        let Event::Key(key) = event::read()? else { continue };
        if key.kind != KeyEventKind::Press {
            continue;
        }
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => state.step(-1),
            KeyCode::Down | KeyCode::Char('j') => state.step(1),
            KeyCode::PageUp => state.step(-page),
            KeyCode::PageDown => state.step(page),
            KeyCode::Home => state.step(-(state.rows.len() as isize)),
            KeyCode::End => state.step(state.rows.len() as isize),
            KeyCode::Char(' ') => state.toggle(),
            KeyCode::Char('a') => state.select_all(true),
            KeyCode::Char('n') => state.select_all(false),
            KeyCode::Char('h') => state.toggle_hide_empty(),
            KeyCode::Char('s') if cfg!(target_os = "macos") => return Ok(Choice::SnapshotsOnly),
            KeyCode::Enter if state.items.iter().any(|i| i.selected && i.keep_reason.is_none()) => {
                return Ok(Choice::Review);
            }
            KeyCode::Char('q') | KeyCode::Esc => return Ok(Choice::Quit),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return Ok(Choice::Quit),
            _ => {}
        }
    }
}
