use i3_wm_scripts::cycle;
use i3_wm_scripts::die;
use i3_wm_scripts::dmenu;
use i3_wm_scripts::focus;
use i3_wm_scripts::tree;
fn main() {
    let (cur, w) = tree().unwrap_or_else(|e| die(e));
    if w.is_empty() {
        return;
    }
    let mut rows = Vec::new();
    for ((c, t), ids) in &w {
        let mult = if ids.len() > 1 {
            format!(" x{}", ids.len())
        } else {
            String::new()
        };
        rows.push((format!("({c}{mult}) {t}"), ids.clone(), t.clone()))
    }
    rows.sort_by_key(|x| x.0.to_lowercase());
    let input = rows
        .iter()
        .map(|x| x.0.as_str())
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let args: Vec<String> = std::env::args().skip(1).collect();
    let selected = dmenu(&args, &input).unwrap_or_else(|_| std::process::exit(1));
    let Some(row) = rows.iter().find(|x| x.0 == selected) else {
        return;
    };
    focus(cycle(cur, &row.1)).unwrap_or_else(|e| die(e));
    let escaped = regex::escape(&row.2);
    std::fs::write(i3_wm_scripts::query_path(), format!("^{escaped}$"))
        .unwrap_or_else(|e| die(e));
}
