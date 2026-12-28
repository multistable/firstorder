// SPDX-License-Identifier: Apache-2.0
//! The rules that GitHub applies to `main`, as its API gives them (`GET /repos/{owner}/{repo}/rules/branches/main`), held to what `.github/rules.toml` names. Each rule that the file names is there with the parameters that the file gives it, no more and no other, and no rule is there that the file does not name.

use serde_json::{Map, Value};

use crate::finding::{Failure, Finding};
use crate::tool::malformed;

/// The file that names the rules, from the root.
pub(crate) const FILE: &str = ".github/rules.toml";

/// The rule of every finding.
pub(crate) const RULE: &str = "CI-003";

/// Returns a finding for each way in which `live`, the API's answer, differs from `named`, the file's text, each saying the rule's `fix`; or the failure of the one that is not of its form.
pub(crate) fn judge(named: &str, live: &str, fix: &str) -> Result<Vec<Finding>, Failure> {
    let fails = |why: &str| Failure::new("xtask", why, "see that the rules were read whole");
    let opens: Vec<usize> = named
        .lines()
        .enumerate()
        .filter(|(_, line)| line.trim() == "[[rule]]")
        .map(|(at, _)| at + 1)
        .collect();
    let named: toml::Table =
        toml::from_str(named).map_err(|error| malformed(FILE, &error, "correct the file"))?;
    let named =
        serde_json::to_value(named).map_err(|error| malformed(FILE, &error, "correct the file"))?;
    let named = named
        .get("rule")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let live: Value = serde_json::from_str(live)
        .map_err(|error| fails(&format!("the API's answer cannot be read: {error}")))?;
    let live = live
        .as_array()
        .ok_or_else(|| fails("the API's answer is no list of rules"))?;
    let kind = |rule: &Value| {
        rule.get("type")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let mut found = Vec::new();
    for (at, rule) in named.iter().enumerate() {
        let name = kind(rule);
        let wanted = rule.get("parameters").cloned().unwrap_or(Value::Null);
        let there: Vec<&Value> = live.iter().filter(|one| kind(one) == name).collect();
        let differing = there
            .iter()
            .map(|one| differ(one.get("parameters").unwrap_or(&Value::Null), &wanted));
        let what = match differing.min_by_key(Vec::len) {
            None => format!("`main` has no rule `{name}`."),
            Some(keys) if keys.is_empty() => continue,
            Some(keys) => format!(
                "`main`'s rule `{name}` differs from the file in {}.",
                keys.join(", ")
            ),
        };
        found.push(finding(opens.get(at).copied().unwrap_or(1), &what, fix));
    }
    for one in live {
        let name = kind(one);
        if !named.iter().any(|rule| kind(rule) == name) {
            found.push(finding(
                1,
                &format!("`main` has the rule `{name}`, which the file does not name."),
                fix,
            ));
        }
    }
    Ok(found)
}

/// Returns the table that `value` is, `empty` where it is none at all, and nothing where it is another value.
fn table<'a>(value: &'a Value, empty: &'a Map<String, Value>) -> Option<&'a Map<String, Value>> {
    if value.is_null() {
        Some(empty)
    } else {
        value.as_object()
    }
}

/// Returns the parameters whose values differ between `live` and `wanted`, or that one has and the other does not, by name; where either is no table, `-` stands for the whole.
fn differ(live: &Value, wanted: &Value) -> Vec<String> {
    let empty = Map::new();
    let (Some(live), Some(wanted)) = (table(live, &empty), table(wanted, &empty)) else {
        return if same(live, wanted) {
            Vec::new()
        } else {
            vec!["-".to_owned()]
        };
    };
    let mut keys: Vec<&String> = live.keys().chain(wanted.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .filter(|key| !matches!((live.get(*key), wanted.get(*key)), (Some(one), Some(other)) if same(one, other)))
        .map(|key| format!("`{key}`"))
        .collect()
}

/// Whether `live` and `wanted` say the same: each key of a table with the same, the items of a list in any order, and every other value as it is.
fn same(live: &Value, wanted: &Value) -> bool {
    match (live, wanted) {
        (Value::Object(live), Value::Object(wanted)) => {
            live.len() == wanted.len()
                && wanted
                    .iter()
                    .all(|(key, value)| live.get(key).is_some_and(|there| same(there, value)))
        }
        (Value::Array(live), Value::Array(wanted)) => {
            live.len() == wanted.len()
                && wanted
                    .iter()
                    .all(|value| live.iter().any(|there| same(there, value)))
        }
        _ => live == wanted,
    }
}

/// Returns the finding at the `line` of the file, with the rule's `fix`.
fn finding(line: usize, what: &str, fix: &str) -> Finding {
    Finding {
        path: FILE.to_owned(),
        line: u32::try_from(line).unwrap_or(1),
        rule: RULE.to_owned(),
        message: what.to_owned(),
        fix: fix.to_owned(),
    }
}
