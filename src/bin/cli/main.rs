//! Terminal version of the cleanup: the same scan, rules and snapshot handling as the GUI.

mod ask_yes_no;
mod group_color;
mod review_plan;
mod run_plan;
mod run_snapshots;
mod scan_with_progress;
mod select;
mod truncate;

use std::thread;
use std::time::Duration;

use freq_storage_cleanup::clean::build_plan;
use freq_storage_cleanup::listing::format_size;
use freq_storage_cleanup::rules::home;

use review_plan::review_plan;
use run_plan::run_plan;
use run_snapshots::run_snapshots;
use scan_with_progress::scan_with_progress;
use select::{Choice, SelectState, run_select};

fn main() -> std::io::Result<()> {
    let scan = scan_with_progress();
    let free_before = scan.disk.map(|d| d.free);
    let mut state = SelectState::new(scan.items, home());

    loop {
        match run_select(&mut state, scan.disk)? {
            Choice::Quit => return Ok(()),
            Choice::SnapshotsOnly => break,
            Choice::Review => {
                let plan = build_plan(&state.items);
                if !review_plan(&plan, state.selected_size()) {
                    continue;
                }
                println!();
                run_plan(&plan);
                break;
            }
        }
    }

    // Local snapshots are Time Machine, which only macOS has.
    if cfg!(target_os = "macos") {
        run_snapshots();
    }

    println!("\nRe-scanning…");
    // Gives APFS time to report freed space.
    thread::sleep(Duration::from_secs(2));
    let after = scan_with_progress().disk.map(|d| d.free);
    match (free_before, after) {
        (Some(before), Some(after)) => println!(
            "Freed {}. Free space is now {}.",
            format_size(after.saturating_sub(before)),
            format_size(after)
        ),
        _ => println!("Can't read free space."),
    }
    println!("APFS can take a moment to report freed space. Run again if the number looks low.");
    Ok(())
}
