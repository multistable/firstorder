// SPDX-License-Identifier: Apache-2.0
//! Reads ast-grep's JSON, a match on each line. It counts lines from 0.

use serde_json::Value;

use super::{Told, number};

/// Returns each match of a rule, which the rule's id names up to a dot.
pub(super) fn read(stdout: &str) -> Vec<Told> {
    stdout.lines().filter_map(matched).collect()
}

/// Reads one line.
fn matched(line: &str) -> Option<Told> {
    let said: Value = serde_json::from_str(line).ok()?;
    let text = |key: &str| said.get(key).and_then(Value::as_str);
    let rule = text("ruleId")?.split('.').next()?.to_owned();
    let line = number(said.pointer("/range/start/line")?)? + 1;
    let at = Some((text("file")?, line));
    Some(Told::new(Some(rule), at, text("message")?, text("note")))
}
