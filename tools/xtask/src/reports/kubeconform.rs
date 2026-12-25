// SPDX-License-Identifier: Apache-2.0
//! Reads kubeconform's JSON, as `-output json` prints it: one object, whose `resources` are those that are not valid, each with its file, its kind, its name and its status. It names no line.

use serde_json::Value;

use super::Told;

/// Returns each manifest that its schema refuses, or that cannot be judged, at its file, in kubeconform's order. One that is valid, skipped or empty is none.
pub(super) fn read(stdout: &str) -> Vec<Told> {
    let said: Value = serde_json::from_str(stdout).unwrap_or_default();
    let resources = said.get("resources").and_then(Value::as_array);
    resources
        .into_iter()
        .flatten()
        .filter_map(refused)
        .collect()
}

/// Reads one manifest: its schema's errors, each at the path of its value, or kubeconform's words where it could not judge it, as where no schema of its kind is there.
fn refused(said: &Value) -> Option<Told> {
    let text = |value: &Value, key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
    let (file, kind, name) = (
        text(said, "filename")?,
        text(said, "kind")?,
        text(said, "name")?,
    );
    let version = text(said, "version").unwrap_or_default();
    let errors = said.get("validationErrors").and_then(Value::as_array);
    let errors: Vec<String> = errors
        .into_iter()
        .flatten()
        .filter_map(|error| {
            Some(format!(
                "at `{}`: {}",
                text(error, "path")?,
                text(error, "msg")?
            ))
        })
        .collect();
    let what = match text(said, "status")?.as_str() {
        "statusInvalid" if !errors.is_empty() => {
            format!(
                "the {kind} `{name}` of `{version}` does not pass its schema: {}",
                errors.join("; ")
            )
        }
        "statusInvalid" | "statusError" => {
            format!(
                "the {kind} `{name}` of `{version}` is not judged: {}",
                text(said, "msg")?
            )
        }
        _ => return None,
    };
    Some(Told::new(None, Some((&file, 1)), &what, None))
}
