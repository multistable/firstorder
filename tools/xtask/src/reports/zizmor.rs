// SPDX-License-Identifier: Apache-2.0
//! Reads zizmor's JSON: one array of findings, each with its places, of which one is the primary. It counts lines from 0.

use serde_json::Value;

use super::{Told, number};

/// Returns each finding, at its primary place, named `zizmor/<audit>`.
pub(super) fn read(stdout: &str) -> Vec<Told> {
    let said: Value = serde_json::from_str(stdout).unwrap_or_default();
    let found = said.as_array().into_iter().flatten();
    found.filter_map(finding).collect()
}

/// Reads one finding.
fn finding(said: &Value) -> Option<Told> {
    let text = |value: &Value, key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
    let places = said.get("locations")?.as_array()?;
    let primary = places
        .iter()
        .find(|place| place.pointer("/symbolic/kind").and_then(Value::as_str) == Some("Primary"));
    let place = primary.or_else(|| places.first())?;
    let path = place
        .pointer("/symbolic/key/Local/given_path")
        .or_else(|| place.pointer("/symbolic/key/Local/verbatim_path"))?
        .as_str()?;
    let line = number(place.pointer("/concrete/location/start_point/row")?)? + 1;
    let what = text(said, "desc")?;
    let why = text(place.get("symbolic")?, "annotation")
        .map_or(what.clone(), |why| format!("{what}: {why}"));
    let rule = format!("zizmor/{}", text(said, "ident")?);
    let fix = text(said, "url").map(|url| format!("Do as {url} says."));
    Some(Told::new(
        Some(rule),
        Some((path, line)),
        &why,
        fix.as_deref(),
    ))
}
