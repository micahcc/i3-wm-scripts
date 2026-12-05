//! Ask i3 to execute a command in the current working directory.

use std::borrow::Cow;
use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(about = "Run a command through i3")]
struct Args {
    /// Set DESKTOP_STARTUP_ID for the launched command.
    #[arg(long, conflicts_with = "no_startup_id")]
    startup_id: bool,

    /// Do not set DESKTOP_STARTUP_ID.
    #[arg(long)]
    no_startup_id: bool,

    /// Executable and arguments to run (not interpreted by a shell).
    #[arg(
        required = true,
        trailing_var_arg = true,
        allow_hyphen_values = true
    )]
    command: Vec<String>,
}

fn escape_i3_double_quoted(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

fn main() -> ExitCode {
    let args = Args::parse();
    let startup = if args.startup_id {
        ""
    } else {
        "--no-startup-id "
    };
    let cwd = std::env::current_dir().unwrap_or_else(|error| panic!("{error}"));
    let mut shell_command = format!(
        "cd {} && exec",
        shell_escape::unix::escape(Cow::Owned(
            cwd.to_string_lossy().into_owned()
        ))
    );
    for arg in &args.command {
        shell_command.push(' ');
        shell_command.push_str(&shell_escape::unix::escape(Cow::Borrowed(arg)));
    }
    let full = format!(
        "exec {startup}\"{}\"",
        escape_i3_double_quoted(&shell_command)
    );
    match i3_wm_scripts::command(&full) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
