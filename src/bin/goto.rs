//! Choose an i3 mark with dmenu and focus its window.

use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(about = "Choose a marked window using dmenu")]
struct Args {
    /// Arguments forwarded to dmenu.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    dmenu_args: Vec<String>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let marks =
        i3_wm_scripts::marks().unwrap_or_else(|error| panic!("{error}"));

    let selected = match i3_wm_scripts::dmenu_prompt(
        "jump",
        &args.dmenu_args,
        &(marks.join("\n") + "\n"),
    ) {
        Ok(selected) => selected,
        Err(code) => return ExitCode::from(code as u8),
    };

    let command = format!(r#"[con_mark="{selected}"] focus"#);
    i3_wm_scripts::command(&command).unwrap_or_else(|error| panic!("{error}"));
    ExitCode::SUCCESS
}
