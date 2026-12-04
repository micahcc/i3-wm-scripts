use std::process::Command;
use std::process::Stdio;
fn main() {
    let o = Command::new("xsel").output().unwrap();
    if String::from_utf8_lossy(&o.stdout).lines().count() <= 1 {
        let mut x = Command::new("xsel").stdout(Stdio::piped()).spawn().unwrap();
        let mut v = Command::new("xvkbd")
            .args(["-xsendevent", "-file", "-"])
            .stdin(x.stdout.take().unwrap())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let _ = x.wait();
        let _ = v.wait();
    }
}
