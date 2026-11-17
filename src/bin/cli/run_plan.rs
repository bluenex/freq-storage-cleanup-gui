use std::io::{self, Write};

use freq_storage_cleanup::clean::{Step, execute};

use super::truncate::truncate;

const BAR_WIDTH: usize = 24;

/// Redraws the bottom status line: a bar, the step count and the step that is running.
fn draw_progress(done: usize, total: usize, current: &str, width: usize) {
    let filled = done * BAR_WIDTH / total.max(1);
    let line = format!(
        "{}{} {done}/{total}  {current}",
        "█".repeat(filled),
        "░".repeat(BAR_WIDTH - filled)
    );
    print!("\r\x1b[2K{}", truncate(&line, width.saturating_sub(1)));
    let _ = io::stdout().flush();
}

/// Runs the steps one by one. Log lines scroll above a progress line that stays at the bottom.
pub fn run_plan(plan: &[Step]) {
    let width = crossterm::terminal::size().map_or(80, |(w, _)| w as usize);
    let total = plan.len();
    let mut failed = 0;
    for (i, step) in plan.iter().enumerate() {
        let current = step.to_string();
        draw_progress(i, total, &current, width);
        execute(std::slice::from_ref(step), |line| {
            if line.trim_start().starts_with("FAILED") {
                failed += 1;
            }
            print!("\r\x1b[2K{line}\n");
            draw_progress(i, total, &current, width);
        });
    }
    print!("\r\x1b[2K");
    match failed {
        0 => println!("Done: {total} step(s) ran."),
        n => println!("Done: {total} step(s) ran, {n} failed. See the lines marked FAILED above."),
    }
}
