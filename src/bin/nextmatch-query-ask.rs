fn main() {
    let q = i3_wm_scripts::dmenu(&["-p".into(), "/".into()], "")
        .unwrap_or_else(|_| std::process::exit(1));
    std::fs::write(i3_wm_scripts::query_path(), &q).unwrap();
    let _ = std::process::Command::new("nextmatch").arg(q).status();
}
