//! Select an open i3 window with dmenu and focus it.

use std::process::ExitCode;

use clap::Parser;
use i3_wm_scripts::cycle;
use i3_wm_scripts::dmenu;
use i3_wm_scripts::focus;
use i3_wm_scripts::tree;

#[derive(Parser)]
#[command(about = "Select an open window using dmenu")]
struct Args {
    /// Arguments forwarded to dmenu.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    dmenu_args: Vec<String>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let (current, windows) = tree().unwrap_or_else(|error| panic!("{error}"));
    if windows.is_empty() {
        return ExitCode::SUCCESS;
    }

    let mut rows = Vec::new();
    for ((class, title), ids) in &windows {
        let count = if ids.len() > 1 {
            format!(" x{}", ids.len())
        } else {
            String::new()
        };
        rows.push((
            format!("({class}{count}) {title}"),
            ids.clone(),
            title.clone(),
        ));
    }
    rows.sort_by_key(|row| row.0.to_lowercase());
    let input = rows
        .iter()
        .map(|row| row.0.as_str())
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let selected = match dmenu(&args.dmenu_args, &input) {
        Ok(selected) => selected,
        Err(code) => return ExitCode::from(code as u8),
    };
    let Some(row) = rows.iter().find(|row| row.0 == selected) else {
        return ExitCode::SUCCESS;
    };
    focus(cycle(current, &row.1)).unwrap_or_else(|error| panic!("{error}"));
    let escaped = regex::escape(&row.2);
    std::fs::write(i3_wm_scripts::query_path(), format!("^{escaped}$"))
        .unwrap_or_else(|error| panic!("{error}"));
    ExitCode::SUCCESS
}
