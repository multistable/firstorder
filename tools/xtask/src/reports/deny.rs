// SPDX-License-Identifier: Apache-2.0
//! Reads cargo-deny's JSON, which it prints on standard error.
//!
//! What a message becomes is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use serde_json::Value;

use super::{Told, number};

/// The file that holds the policy.
const POLICY: &str = "deny.toml";

/// What to do about a crate that reaches a driver past its one door.
const DOOR: &str = "reach the system through the crate that is its door, or name the new door in `wrappers` of its line in `deny.toml`";

/// Returns each fault that the policy refuses.
pub(super) fn read(stderr: &str) -> Vec<Told> {
    stderr.lines().filter_map(fault).collect()
}

/// Reads one line. A fault of a crate is told at the lock file, with who depends on the crate; one of the policy itself, at its line there.
fn fault(line: &str) -> Option<Told> {
    let said: Value = serde_json::from_str(line).ok()?;
    let fields = said.get("fields")?;
    let code = fields.get("code")?.as_str()?;
    let driver = matches!(code, "banned" | "unmatched-wrapper");
    if fields["severity"] != "error" && !driver {
        return None;
    }
    let labels = fields["labels"].as_array()?.iter();
    let notes = labels.clone().filter_map(|label| {
        let (span, says) = (label["span"].as_str()?, label["message"].as_str()?);
        let says = if says == "reason" {
            span.to_owned()
        } else {
            format!("{says}: `{span}`")
        };
        (!span.is_empty() && !says.starts_with(':')).then_some(says)
    });
    let notes = notes.collect::<Vec<_>>().join("; ");
    let name = |node: &Value| node.pointer("/Krate/name")?.as_str().map(str::to_owned);
    let graph = fields.pointer("/graphs/0");
    let of = graph.and_then(|graph| {
        let parents = graph["parents"].as_array().into_iter().flatten();
        let by: Vec<String> = parents.filter_map(name).collect();
        let by = if by.is_empty() {
            String::new()
        } else {
            format!(", which `{}` depends on", by.join("`, `"))
        };
        Some(format!("the crate `{}`{by}: ", name(graph)?))
    });
    let at = match &of {
        Some(_) => ("Cargo.lock", 1),
        None => (
            POLICY,
            labels
                .clone()
                .find_map(|label| number(&label["line"]))
                .unwrap_or(1),
        ),
    };
    let message = fields["message"].as_str()?;
    let (of, says) = (
        of.unwrap_or_default(),
        if notes.is_empty() { "" } else { ". " },
    );
    let rule = if driver {
        "MAP-006".to_owned()
    } else {
        format!("cargo-deny/{code}")
    };
    Some(Told::new(
        Some(rule),
        Some(at),
        &format!("{of}{message}{says}{notes}"),
        driver.then_some(DOOR),
    ))
}
