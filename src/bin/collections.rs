use pawbit::sdk;
use std::{path::PathBuf, process::ExitCode};
fn main() -> ExitCode {
    let root = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(pawbit::storage::collections);
    let c = sdk::scan(&root);
    println!("{}: {} valid items", root.display(), c.items.len());
    for e in &c.errors {
        eprintln!("{e}");
    }
    if c.errors.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
