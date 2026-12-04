use std::process::Command;
use std::process::Stdio;
fn main() {
    select("mark", false)
}
pub fn select(prompt: &str, remove: bool) {
    let o = Command::new("i3-msg")
        .args(["-t", "get_marks"])
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    let input = v
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|x| x.as_str())
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let mut d = Command::new("dmenu")
        .arg("-p")
        .arg(prompt)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    d.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let s = d.wait_with_output().unwrap();
    let name = String::from_utf8_lossy(&s.stdout).trim().to_string();
    if name.is_empty() {
        std::process::exit(1)
    }
    let _ = Command::new("i3-msg")
        .args(if remove {
            vec!["unmark", &name]
        } else {
            vec!["mark", &name]
        })
        .status();
}
