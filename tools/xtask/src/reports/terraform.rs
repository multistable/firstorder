// SPDX-License-Identifier: Apache-2.0
//! Reads what Terraform prints as JSON: one object of `validate -json`, whose `diagnostics` are its errors and warnings; or the lines of `init -json` and `test -json`, each an object, of which each of `type` `diagnostic` is one. A diagnostic names its file from the module's folder, and the line where it starts; one of no file names none. A diagnostic of a test names its run and its file of tests.

use serde_json::Value;

use super::Told;

/// Returns each error and warning that Terraform names, under `rule`, in its order, each placed from the module's folder.
pub(crate) fn read(stdout: &str, rule: &str) -> Vec<Told> {
    let whole: Option<Value> = serde_json::from_str(stdout).ok();
    let diagnostics = whole.as_ref().and_then(|whole| whole.get("diagnostics"));
    let said: Vec<(Value, Option<String>)> = match diagnostics.and_then(Value::as_array) {
        Some(all) => all.iter().map(|one| (one.clone(), None)).collect(),
        None => stdout
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter(|line| line.get("type").and_then(Value::as_str) == Some("diagnostic"))
            .filter_map(|line| {
                let run = text(&line, "@testrun").map(|run| {
                    let file = text(&line, "@testfile").unwrap_or_default();
                    format!("the run `{run}` of `{file}`: ")
                });
                Some((line.get("diagnostic")?.clone(), run))
            })
            .collect(),
    };
    said.iter()
        .filter_map(|(one, run)| told(one, run.as_deref().unwrap_or_default(), rule))
        .collect()
}

/// Reads one diagnostic: its summary and its detail, at its file and line where it names them.
fn told(diagnostic: &Value, run: &str, rule: &str) -> Option<Told> {
    let summary = text(diagnostic, "summary")?;
    let detail = text(diagnostic, "detail").unwrap_or_default();
    let range = diagnostic.get("range");
    let file = range.and_then(|range| text(range, "filename"));
    let line = range
        .and_then(|range| range.get("start")?.get("line"))
        .and_then(super::number);
    let at = file.as_deref().map(|file| (file, line.unwrap_or(1)));
    let message = match detail.trim() {
        "" => format!("{run}{summary}"),
        detail => format!("{run}{summary}: {detail}"),
    };
    Some(Told::new(Some(rule.to_owned()), at, &message, None))
}

/// Returns the text of `key` in `value`, where it is one.
fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}
