use std::process::Command;

fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''").replace('"', "\\\""))
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let startup = if args.first().is_some_and(|x| x == "--startup-id") {
        args.remove(0);
        ""
    } else if args.first().is_some_and(|x| x == "--no-startup-id") {
        args.remove(0);
        "--no-startup-id "
    } else {
        "--no-startup-id "
    };
    if args.first().is_some_and(|x| x == "--") {
        args.remove(0);
    }
    if args.is_empty() {
        eprintln!("i3-exec: missing command");
        std::process::exit(64);
    }
    let command = args.iter().map(|x| quote(x)).collect::<Vec<_>>().join(" ");
    let cwd = std::env::current_dir().unwrap_or_else(|e| i3_wm_scripts::die(e));
    let full = format!(
        "exec {startup}\"cd {} && exec {command}\"",
        quote(&cwd.to_string_lossy())
    );
    let _ = Command::new("i3-msg").args(["-q", &full]).status();
}
