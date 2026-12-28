// SPDX-License-Identifier: Apache-2.0
//! Reads cargo-deny's JSON, which it prints on standard error.
//!
//! What a message becomes is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::path::Path;

use serde_json::Value;

use super::{Told, number};

/// The file that holds the policy.
const POLICY: &str = "deny.toml";

/// What to do about a crate that names a driver whose line does not list it.
const UNLISTED: &str = "reach the system through a crate that its line lists, or add the crate to `wrappers` of that line in `deny.toml`";

/// Returns each fault that the policy refuses.
pub(super) fn read(root: &Path, stderr: &str) -> Vec<Told> {
    let manifests = manifests(root);
    stderr
        .lines()
        .filter_map(|line| fault(line, &manifests))
        .collect()
}

/// Returns the manifest of each crate of the workspace, by its package's name, with its text.
fn manifests(root: &Path) -> Vec<(String, String, String)> {
    // This second read of the manifests only places a finding at its line. Where it fails, the finding stands at `Cargo.lock`.
    let read = |path: &str| std::fs::read_to_string(root.join(path)).ok();
    let table = |text: &str| toml::from_str::<toml::Table>(text).ok();
    let Some(workspace) = read("Cargo.toml").as_deref().and_then(table) else {
        return Vec::new();
    };
    let members = workspace
        .get("workspace")
        .and_then(|one| one.get("members"))
        .and_then(toml::Value::as_array);
    let folders = members
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str);
    folders
        .filter_map(|folder| {
            let path = format!("{folder}/Cargo.toml");
            let text = read(&path)?;
            let name = table(&text)?
                .get("package")?
                .get("name")?
                .as_str()?
                .to_owned();
            Some((name, path, text))
        })
        .collect()
}

/// Returns where a crate of the workspace named `by` takes the dependency `crate_name`: its manifest, at the line that names it, or at its first line.
fn taken(
    manifests: &[(String, String, String)],
    by: &str,
    crate_name: &str,
) -> Option<(String, u32)> {
    let (_, path, text) = manifests.iter().find(|(name, _, _)| name == by)?;
    let names = |line: &str| {
        let line = line.trim();
        line.split(['=', ' ', '.']).next() == Some(crate_name)
            || line
                .trim_matches(['[', ']'])
                .ends_with(&format!(".{crate_name}"))
    };
    let line = text.lines().position(names).map_or(1, |at| at + 1);
    Some((path.clone(), u32::try_from(line).unwrap_or(1)))
}

/// Reads one line. A fault of a crate is told at the lock file, with who depends on the crate; one of the policy itself, at its line there.
fn fault(line: &str, manifests: &[(String, String, String)]) -> Option<Told> {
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
    // Where a crate of the workspace takes the dependency itself, its manifest is the place; a dependency of a dependency is the lock file's.
    let first = graph.and_then(|graph| {
        let parents = graph["parents"].as_array()?;
        let crate_name = name(graph)?;
        parents
            .iter()
            .filter_map(name)
            .find_map(|by| taken(manifests, &by, &crate_name))
    });
    let at = match (&of, &first) {
        (Some(_), Some((path, line))) => (path.as_str(), *line),
        (Some(_), None) => ("Cargo.lock", 1),
        (None, _) => (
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
        driver.then_some(UNLISTED),
    ))
}
