//! Prompt for a window-search regex, save it, then run nextmatch.

use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(about = "Ask for a window-search pattern")]
struct Args {}

fn main() -> ExitCode {
    let _ = Args::parse();
    let pattern = match i3_wm_scripts::dmenu(&["-p".into(), "/".into()], "") {
        Ok(pattern) => pattern,
        Err(code) => return ExitCode::from(code as u8),
    };
    std::fs::write(i3_wm_scripts::query_path(), &pattern)
        .unwrap_or_else(|error| panic!("{error}"));
    i3_wm_scripts::nextmatch(&pattern)
        .unwrap_or_else(|error| panic!("{error}"));
    ExitCode::SUCCESS
}
