use std::collections::BTreeMap;
use std::io::Write;
use std::process::Command;
use std::process::Stdio;

use serde_json::Value;

pub type Windows = BTreeMap<(String, String), Vec<i64>>;
pub fn tree() -> Result<(Option<i64>, Windows), String> {
    let out = Command::new("i3-msg")
        .args(["-t", "get_tree"])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("i3-msg get_tree failed".into());
    }
    let root: Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    if root["name"] != "root" {
        return Err("unexpected i3 tree root".into());
    }
    let mut stack = vec![&root];
    let mut focus = None;
    let mut wins = Windows::new();
    while let Some(n) = stack.pop() {
        if n["layout"] == "dockarea" {
            continue;
        }
        let children = n["nodes"].as_array();
        if let Some(ch) = children.filter(|x| !x.is_empty()) {
            stack.extend(ch);
            continue;
        }
        if n["geometry"]["width"].as_i64().unwrap_or(0) == 0 || n["type"] != "con" {
            continue;
        }
        let id = n["id"].as_i64().unwrap_or(0);
        if n["focused"] == true {
            focus = Some(id)
        }
        let class = n["window_properties"]["class"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let title = n["name"].as_str().unwrap_or("").trim().to_string();
        wins.entry((class, title)).or_default().push(id);
    }
    Ok((focus, wins))
}
pub fn focus(id: i64) -> Result<(), String> {
    let s = Command::new("i3-msg")
        .arg(format!("[con_id=\"{id}\"] focus"))
        .status()
        .map_err(|e| e.to_string())?;
    if s.success() {
        Ok(())
    } else {
        Err("i3-msg focus failed".into())
    }
}
pub fn cycle(cur: Option<i64>, ids: &[i64]) -> i64 {
    let mut v = ids.to_vec();
    v.sort();
    cur.and_then(|c| v.iter().position(|x| *x == c))
        .map(|i| v[(i + 1) % v.len()])
        .unwrap_or(v[0])
}
pub fn dmenu(args: &[String], input: &str) -> Result<String, i32> {
    let mut c = Command::new("dmenu")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| 1)?;
    c.stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .map_err(|_| 1)?;
    let o = c.wait_with_output().map_err(|_| 1)?;
    if !o.status.success() {
        return Err(o.status.code().unwrap_or(1));
    }
    Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
}
pub fn die(e: impl std::fmt::Display) -> ! {
    eprintln!("{}", e);
    std::process::exit(1)
}
pub fn query_path() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|x| x.join(".query.tmp")))
        .unwrap_or_else(|| ".query.tmp".into())
}
