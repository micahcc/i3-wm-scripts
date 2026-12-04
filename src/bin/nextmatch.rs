use i3_wm_scripts::cycle;
use i3_wm_scripts::die;
use i3_wm_scripts::focus;
use i3_wm_scripts::tree;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() != 1 {
        die("usage: nextmatch [TEXT]")
    }
    let re = regex::RegexBuilder::new(&a[0])
        .case_insensitive(!a[0].chars().any(|c| c.is_ascii_uppercase()))
        .build()
        .unwrap_or_else(|e| die(e));
    let (cur, w) = tree().unwrap_or_else(|e| die(e));
    let ids: Vec<i64> = w
        .iter()
        .filter(|((c, n), _)| {
            re.is_match(c) || re.find(n).is_some_and(|m| m.start() == 0)
        })
        .flat_map(|(_, v)| v.clone())
        .collect();
    if !ids.is_empty() {
        focus(cycle(cur, &ids)).unwrap_or_else(|e| die(e))
    }
}
