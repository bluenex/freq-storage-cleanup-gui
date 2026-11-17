use freq_storage_cleanup::snapshots::{delete_snapshots, list_snapshots};

use super::ask_yes_no::ask_yes_no;

/// Lists local snapshots, keeps the last-backup reference unless you say otherwise, and deletes the rest.
pub fn run_snapshots() {
    println!("\nTime Machine local snapshots");
    println!(
        "Snapshots taken before the cleanup still hold the deleted files. Space comes back only after they are deleted.\n"
    );
    let list = match list_snapshots() {
        Ok(list) => list,
        Err(e) => {
            println!("Can't list snapshots: {e:#}");
            return;
        }
    };
    if list.is_empty() {
        println!("No local snapshots.");
        return;
    }
    for s in &list {
        let tag = match (s.last_backup, s.dataless) {
            (true, _) => "  (last backup, kept)",
            (false, true) => "  (dataless, kept)",
            _ => "",
        };
        println!("  {}{tag}", s.date);
    }
    println!();

    let delete_reference = list.iter().any(|s| s.is_reference())
        && ask_yes_no("Also delete the last-backup snapshot? It makes the next backup rescan the whole disk.");
    let dates: Vec<String> = list
        .iter()
        .filter(|s| !s.is_reference() || delete_reference)
        .map(|s| s.date.clone())
        .collect();
    if dates.is_empty() || !ask_yes_no(&format!("Delete {} snapshot(s)?", dates.len())) {
        return;
    }
    delete_snapshots(&dates, |line| println!("{line}"));
}
