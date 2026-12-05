//! Re-run nextmatch with the most recently saved search pattern.

use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(about = "Repeat the saved window-search pattern")]
struct Args {}

fn main() -> ExitCode {
    let _ = Args::parse();
    let path = i3_wm_scripts::query_path();
    let mut pattern = std::fs::read_to_string(&path).unwrap_or_default();
    if pattern.trim().is_empty() {
        pattern = match i3_wm_scripts::dmenu(
            &["-p".into(), "(empty) /".into()],
            "",
        ) {
            Ok(pattern) => pattern,
            Err(code) => return ExitCode::from(code as u8),
        };
        std::fs::write(path, &pattern)
            .unwrap_or_else(|error| panic!("{error}"));
    }
    i3_wm_scripts::nextmatch(pattern.trim())
        .unwrap_or_else(|error| panic!("{error}"));
    ExitCode::SUCCESS
}
