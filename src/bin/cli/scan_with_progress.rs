use std::io::{self, Write};
use std::sync::Mutex;

use freq_storage_cleanup::scan::{ScanEvent, ScanResult, scan_all};

use super::truncate::truncate;

/// How many unfinished rows to name on the progress line.
const SHOWN_PENDING: usize = 2;

/// Scans and keeps one status line updated on stderr: measured count and what is still running.
pub fn scan_with_progress() -> ScanResult {
    let progress: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new());
    let width = crossterm::terminal::size().map_or(80, |(w, _)| w as usize);
    eprint!("Finding targets…");

    let result = scan_all(&|event| {
        let Ok(mut rows) = progress.lock() else { return };
        match event {
            ScanEvent::Found { labels } => *rows = labels.into_iter().map(|l| (l, false)).collect(),
            ScanEvent::Measured(i) => {
                if let Some(row) = rows.get_mut(i) {
                    row.1 = true;
                }
            }
        }
        let done = rows.iter().filter(|(_, done)| *done).count();
        let pending: Vec<&str> = rows.iter().filter(|(_, d)| !*d).map(|(l, _)| l.as_str()).collect();
        let mut line = format!("Measured {done} of {}", rows.len());
        if !pending.is_empty() {
            line += &format!(
                "  · still measuring {}",
                pending[..pending.len().min(SHOWN_PENDING)].join(", ")
            );
            if pending.len() > SHOWN_PENDING {
                line += &format!(" and {} more", pending.len() - SHOWN_PENDING);
            }
        }
        eprint!("\r\x1b[2K{}", truncate(&line, width.saturating_sub(1)));
        let _ = io::stderr().flush();
    });

    eprint!("\r\x1b[2K");
    result
}
