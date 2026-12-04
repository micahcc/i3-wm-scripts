use std::process::Command;
use std::process::Stdio;
fn main() {
    let o = Command::new("i3-msg")
        .args(["-t", "get_marks"])
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    let text = v
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|x| x.as_str())
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let mut d = Command::new("dmenu")
        .arg("-p")
        .arg("jump")
        .args(std::env::args().skip(1))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    d.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
    let s = String::from_utf8_lossy(&d.wait_with_output().unwrap().stdout)
        .trim()
        .to_string();
    let _ = Command::new("i3-msg")
        .arg(format!("[con_mark=\"{s}\"] focus"))
        .status();
}
