//! Cycle focus through i3 windows whose class or title matches a regular expression.

use clap::Parser;

#[derive(Parser)]
#[command(about = "Focus the next window matching a regular expression")]
struct Args {
    /// Regex matched against window class or title.
    pattern: String,
}

fn main() {
    let args = Args::parse();
    i3_wm_scripts::nextmatch(&args.pattern)
        .unwrap_or_else(|error| panic!("{error}"));
}
