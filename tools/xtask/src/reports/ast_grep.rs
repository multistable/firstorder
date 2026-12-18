// SPDX-License-Identifier: Apache-2.0
//! Reads ast-grep's JSON, a match on each line. It counts lines from 0.

use serde_json::Value;

use super::{Told, number};

/// Returns each match of a rule, which the rule's id names up to a dot. A comment that turns ast-grep off and holds nothing back is LINTS-002's, which ast-grep calls `unused-suppression`.
pub(super) fn read(stdout: &str) -> Vec<Told> {
    stdout.lines().filter_map(matched).collect()
}

/// Reads one line.
fn matched(line: &str) -> Option<Told> {
    let said: Value = serde_json::from_str(line).ok()?;
    let text = |key: &str| said.get(key).and_then(Value::as_str);
    let rule = match text("ruleId")?.split('.').next()? {
        "unused-suppression" => "LINTS-002",
        rule => rule,
    };
    let line = number(said.pointer("/range/start/line")?)? + 1;
    let at = Some((text("file")?, line));
    Some(Told::new(
        Some(rule.to_owned()),
        at,
        text("message")?,
        text("note"),
    ))
}
