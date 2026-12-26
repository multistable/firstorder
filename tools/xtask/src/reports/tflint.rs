// SPDX-License-Identifier: Apache-2.0
//! Reads tflint's JSON, as `--format json` prints it: one object, whose `issues` are the faults that its rules name, each with its rule and its range, and whose `errors` are what it could not read. A file is named from the folder that tflint was started in.

use serde_json::Value;

use super::Told;

/// Returns each fault that a rule of tflint names, as `tflint/<rule>`, and each thing that it could not read, as `tflint`, in its order.
pub(crate) fn read(stdout: &str) -> Vec<Told> {
    let said: Value = serde_json::from_str(stdout).unwrap_or_default();
    let all = |key: &str| {
        said.get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let issues = all("issues").into_iter().filter_map(|issue| {
        let name = issue.get("rule")?.get("name")?.as_str()?.to_owned();
        let message = issue.get("message")?.as_str()?.to_owned();
        Some(placed(&issue, Some(format!("tflint/{name}")), &message))
    });
    let errors = all("errors").into_iter().filter_map(|error| {
        let summary = error.get("summary").and_then(Value::as_str);
        let message = error.get("message")?.as_str()?;
        let message = summary.map_or_else(
            || message.to_owned(),
            |summary| format!("{summary}: {message}"),
        );
        Some(placed(&error, Some("tflint".to_owned()), &message))
    });
    issues.chain(errors).collect()
}

/// Returns the fault of `said`, at the file and the line where its range starts, where it has one.
fn placed(said: &Value, rule: Option<String>, message: &str) -> Told {
    let range = said.get("range");
    let file = range.and_then(|range| range.get("filename")?.as_str());
    let line = range
        .and_then(|range| range.get("start")?.get("line"))
        .and_then(super::number);
    let at = file.map(|file| (file, line.unwrap_or(1)));
    Told::new(rule, at, message, None)
}
