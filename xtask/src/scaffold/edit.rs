use super::Refusal;
use proc_macro2::Span;
use std::{
    cmp::Reverse,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

pub(super) struct Edit {
    at: usize,
    text: String,
}

impl Edit {
    pub(super) fn after(span: Span, text: String) -> Edit {
        Edit {
            at: span.byte_range().end,
            text,
        }
    }
}

pub(super) fn apply(source: &str, mut edits: Vec<Edit>) -> String {
    edits.sort_by_key(|edit| Reverse(edit.at));
    let mut edited = source.to_owned();
    for edit in edits {
        edited.insert_str(edit.at, &edit.text);
    }
    edited
}

pub(super) fn rustfmt(
    root: &Path,
    edition: &str,
    file: &str,
    source: &str,
) -> Result<String, Refusal> {
    let failed =
        |reason: String| Refusal::Format(format!("rustfmt could not format {file}: {reason}"));
    let mut child = Command::new("rustfmt")
        .args(["--edition", edition])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| failed(error.to_string()))?;
    if let Some(mut input) = child.stdin.take() {
        input
            .write_all(source.as_bytes())
            .map_err(|error| failed(error.to_string()))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|error| failed(error.to_string()))?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(failed(reason.lines().next().unwrap_or("it failed").into()));
    }
    String::from_utf8(output.stdout).map_err(|error| failed(error.to_string()))
}
