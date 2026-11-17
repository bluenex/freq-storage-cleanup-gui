use freq_storage_cleanup::clean::Step;
use freq_storage_cleanup::listing::format_size;

use super::ask_yes_no::ask_yes_no;

/// Prints every step that will run and asks before running them.
pub fn review_plan(plan: &[Step], selected_size: u64) -> bool {
    println!(
        "\nAbout to free {}. Files are deleted, not moved to the Trash.\n",
        format_size(selected_size)
    );
    for step in plan {
        println!("  {step}");
    }
    println!();
    ask_yes_no(&format!("Run these {} step(s)?", plan.len()))
}
