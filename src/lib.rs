//! Shared i3 IPC and dmenu helpers used by the command-line utilities.

use std::collections::BTreeMap;
use std::io::Write;
use std::process::Command;
use std::process::Stdio;

use i3ipc::reply::NodeLayout;
use i3ipc::reply::NodeType;
use i3ipc::reply::WindowProperty;
use i3ipc::I3Connection;

/// Window IDs grouped by their `(WM_CLASS, title)` pair.
pub type Windows = BTreeMap<(String, String), Vec<i64>>;

fn connection() -> Result<I3Connection, String> {
    I3Connection::connect()
        .map_err(|error| format!("failed to connect to i3: {error}"))
}

/// Return the focused client ID and all visible client windows in the i3 tree.
pub fn tree() -> Result<(Option<i64>, Windows), String> {
    let root = connection()?
        .get_tree()
        .map_err(|error| format!("failed to get i3 tree: {error}"))?;
    if root.nodetype != NodeType::Root {
        return Err("unexpected i3 tree root".into());
    }

    let mut stack = vec![&root];
    let mut focus = None;
    let mut windows = Windows::new();
    while let Some(node) = stack.pop() {
        if node.layout == NodeLayout::DockArea {
            continue;
        }
        if !node.nodes.is_empty() || !node.floating_nodes.is_empty() {
            stack.extend(node.nodes.iter());
            stack.extend(node.floating_nodes.iter());
            continue;
        }
        if node.geometry.2 == 0 || node.nodetype != NodeType::Con {
            continue;
        }
        if node.focused {
            focus = Some(node.id);
        }
        let class = node
            .window_properties
            .as_ref()
            .and_then(|properties| properties.get(&WindowProperty::Class))
            .cloned()
            .unwrap_or_default();
        let title = node.name.as_deref().unwrap_or("").trim().to_string();
        windows.entry((class, title)).or_default().push(node.id);
    }
    Ok((focus, windows))
}

fn command_reply(command: &str) -> Result<(), String> {
    let reply = connection()?
        .run_command(command)
        .map_err(|error| format!("failed to send i3 command: {error}"))?;
    if let Some(failure) =
        reply.outcomes.iter().find(|outcome| !outcome.success)
    {
        return Err(failure
            .error
            .clone()
            .unwrap_or_else(|| "i3 command failed".into()));
    }
    Ok(())
}

/// Send an arbitrary command string to i3 and report unsuccessful outcomes.
pub fn command(command: &str) -> Result<(), String> {
    command_reply(command)
}

/// Focus the container with the given i3 container ID.
pub fn focus(id: i64) -> Result<(), String> {
    command_reply(&format!(r#"[con_id="{id}"] focus"#))
}

/// Return all marks currently set on i3 containers.
pub fn marks() -> Result<Vec<String>, String> {
    connection()?
        .get_marks()
        .map(|reply| reply.marks)
        .map_err(|error| format!("failed to get i3 marks: {error}"))
}

/// Show the existing marks in dmenu and return the selected mark, or `None` on cancellation.
pub fn select_mark(prompt: &str) -> Result<Option<String>, String> {
    let available = marks()?;
    let input = available.join("\n") + "\n";
    dmenu_prompt(prompt, &[], &input).map(Some).or_else(|code| {
        if code == 1 {
            Ok(None)
        } else {
            Err(format!("dmenu exited with {code}"))
        }
    })
}

/// Set or remove a mark on the currently focused i3 container.
pub fn set_mark(name: &str, remove: bool) -> Result<(), String> {
    let command = if remove { "unmark" } else { "mark" };
    command_reply(&format!("{command} {name}"))
}

/// Focus the next client window matching the case-aware pattern.
pub fn nextmatch(pattern: &str) -> Result<(), String> {
    let regex = regex::RegexBuilder::new(pattern)
        .case_insensitive(
            !pattern
                .chars()
                .any(|character| character.is_ascii_uppercase()),
        )
        .build()
        .map_err(|error| format!("invalid window pattern: {error}"))?;
    let (current, windows) = tree()?;
    let matches: Vec<i64> = windows
        .iter()
        .filter(|((class, title), _)| {
            regex
                .find(class)
                .is_some_and(|matched| matched.start() == 0)
                || regex.find(title).is_some()
        })
        .flat_map(|(_, ids)| ids.iter().copied())
        .collect();
    if !matches.is_empty() {
        focus(cycle(current, &matches))?;
    }
    Ok(())
}

/// Return the next sorted ID, cycling after the current one (or starting at the first).
pub fn cycle(cur: Option<i64>, ids: &[i64]) -> i64 {
    let mut ids = ids.to_vec();
    ids.sort();
    cur.and_then(|current| ids.iter().position(|id| *id == current))
        .map(|index| ids[(index + 1) % ids.len()])
        .unwrap_or(ids[0])
}

/// Run dmenu with a prompt and extra options, providing choices on standard input.
pub fn dmenu_prompt(
    prompt: &str,
    args: &[String],
    input: &str,
) -> Result<String, i32> {
    let mut options = vec!["-p".to_string(), prompt.to_string()];
    options.extend_from_slice(args);
    dmenu(&options, input)
}

/// Run dmenu with options and input, returning its selected line or exit status.
pub fn dmenu(args: &[String], input: &str) -> Result<String, i32> {
    let mut child = Command::new("dmenu")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| 1)?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .map_err(|_| 1)?;
    let output = child.wait_with_output().map_err(|_| 1)?;
    if !output.status.success() {
        return Err(output.status.code().unwrap_or(1));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Location for the helper utilities' saved search pattern.
pub fn query_path() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join(".query.tmp")))
        .unwrap_or_else(|| ".query.tmp".into())
}
