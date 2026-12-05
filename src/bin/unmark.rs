//! Remove a user-selected mark from an i3 window.

use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(about = "Remove a mark from a window")]
struct Args {}

fn main() -> ExitCode {
    let _ = Args::parse();
    let name = i3_wm_scripts::select_mark("unmark")
        .unwrap_or_else(|error| panic!("{error}"));
    let Some(name) = name.filter(|name| !name.is_empty()) else {
        return ExitCode::from(1);
    };
    i3_wm_scripts::set_mark(&name, true)
        .unwrap_or_else(|error| panic!("{error}"));
    ExitCode::SUCCESS
}
