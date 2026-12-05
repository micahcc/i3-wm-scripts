//! Select a Vimb bookmark with dmenu and open its URL.

use std::io::Write;
use std::process::Command;
use std::process::Stdio;

use clap::Parser;
#[derive(Parser)]
#[command(about = "Choose a Vimb bookmark")]
struct Args {
    /// dmenu executable followed by its arguments.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    dmenu_args: Vec<String>,
}

fn main() {
    let args = Args::parse();
    let home = std::env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| {
        format!("{}/.config", std::env::var("HOME").unwrap())
    });
    let data =
        std::fs::read_to_string(format!("{home}/vimb/bookmark")).unwrap();
    let mut choices = Vec::new();
    for l in data.lines() {
        if l.starts_with('#') {
            continue;
        }
        let mut p = l.splitn(3, '\t');
        let url = p.next().unwrap_or("").trim();
        let title = p.next().unwrap_or("").trim();
        let tags = p
            .next()
            .unwrap_or("")
            .split_whitespace()
            .map(|x| format!("#{x}"))
            .collect::<Vec<_>>()
            .join(" ");
        let label = format!(
            "{}{}        ({url})",
            if title.is_empty() {
                String::new()
            } else {
                format!("{title}        ")
            },
            tags
        );
        choices.push((label, url.to_string()));
    }
    let input = choices
        .iter()
        .map(|x| x.0.as_str())
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let mut d = Command::new(
        args.dmenu_args
            .first()
            .map(String::as_str)
            .unwrap_or("dmenu"),
    )
    .args(args.dmenu_args.iter().skip(1))
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .spawn()
    .unwrap();
    d.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let chosen = String::from_utf8_lossy(&d.wait_with_output().unwrap().stdout)
        .trim()
        .to_string();
    let url = choices
        .iter()
        .find(|x| x.0 == chosen)
        .map(|x| x.1.as_str())
        .unwrap_or(&chosen);
    let _ = Command::new("vimb").arg(url).spawn();
}
