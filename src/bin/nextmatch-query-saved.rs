fn main() {
    let p = i3_wm_scripts::query_path();
    let q = std::fs::read_to_string(&p).unwrap_or_default();
    if q.trim().is_empty() {
        let q = i3_wm_scripts::dmenu(&["-p".into(), "(empty) /".into()], "")
            .unwrap_or_else(|_| std::process::exit(1));
        std::fs::write(p, &q).unwrap();
        let _ = std::process::Command::new("nextmatch").arg(q).status();
    } else {
        let _ = std::process::Command::new("nextmatch")
            .arg(q.trim())
            .status();
    }
}
