// SPDX-License-Identifier: Apache-2.0
//! The rows, the contexts and the layers of the answer against the map of the workspace.

use std::sync::LazyLock;

use firstorder_wire::{Description, generated};
use serde_json::Value;
use toml::Table;

/// The map of the workspace, as the repository holds it.
const MAP: &str = include_str!("../../../map.toml");

/// The schema of the description, the first file that the crate generates, as its type says it now. It is made once, however often a test reads it, since the crate writes every contract to give this one.
static SCHEMA: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(&generated()[0].text).unwrap());

/// The values that the schema keeps because they were published, and that the map and the answer no longer list: the name of the type, and the value.
const KEPT: [(&str, &str); 2] = [("Row", "connectors"), ("Row", "pages")];

/// Each list that both sides state: its name in the answer and in the map, the name of its sections in the map, and the name of its type in the schema.
const LISTS: [(&str, &str, &str); 3] = [
    ("rows", "row", "Row"),
    ("contexts", "context", "Context"),
    ("layers", "layer", "Layer"),
];

/// A part as one side states it: its name, and what it is about.
type Stated = (String, String);

/// Returns the parts that `map` lists under `list`, in its order, each with the sentence of its section, or none where the map has another form.
fn mapped(map: &str, list: &str, section: &str) -> Option<Vec<Stated>> {
    let map: Table = map.parse().ok()?;
    map.get(list)?
        .as_array()?
        .iter()
        .map(|name| {
            let name = name.as_str()?;
            let says = map.get(section)?.get(name)?.get("says")?.as_str()?;
            Some((name.to_owned(), says.to_owned()))
        })
        .collect()
}

/// Returns the parts that the answer lists under `list`, in its order, each with the sentence that the schema gives it, or none where a part is in the one and not in the other, but for a value that `KEPT` names.
fn answered(list: &str, kind: &str) -> Option<Vec<Stated>> {
    let answer = serde_json::to_value(Description::of("1.2.3")).ok()?;
    let names = answer.get(list)?.as_array()?;
    let cases = SCHEMA
        .pointer(&format!("/$defs/{kind}/x-known-values"))?
        .as_object()?;
    let kept = KEPT.iter().filter(|(of, _)| *of == kind);
    if cases.len() != names.len() + kept.clone().count()
        || kept.clone().any(|(_, value)| !cases.contains_key(*value))
    {
        return None;
    }
    names
        .iter()
        .map(|name| {
            let name = name.as_str()?;
            Some((name.to_owned(), cases.get(name)?.as_str()?.to_owned()))
        })
        .collect()
}

/// Returns the names of the lists in which the answer and `map` differ, in a name, a sentence or the order, or none where either has another form.
fn differing(map: &str) -> Option<Vec<&'static str>> {
    let mut found = Vec::new();
    for (list, section, kind) in LISTS {
        if answered(list, kind)? != mapped(map, list, section)? {
            found.push(list);
        }
    }
    Some(found)
}

/// The answer and the map name the same rows, contexts and layers, in one order, and say the same of each.
///
/// Scenario: the description is compared with `crates/map.toml`.
///
/// Expected behavior:
/// - nothing differs;
/// - there are eight rows, five contexts and six layers.
#[test]
fn the_answer_and_the_map_agree() {
    assert_eq!(differing(MAP).unwrap(), [""; 0]);
    assert_eq!(answered("rows", "Row").unwrap().len(), 8);
    assert_eq!(answered("contexts", "Context").unwrap().len(), 5);
    assert_eq!(answered("layers", "Layer").unwrap().len(), 6);
}

/// A map that says anything else is found.
///
/// Scenario: the map is planted with one fault at a time: a context taken out, a row put in, two contexts exchanged, another sentence for a row, a layer taken out and another sentence for a layer.
///
/// Expected behavior:
/// - each is found in its own list, and in no other.
#[test]
fn a_planted_map_differs() {
    let missing = planted(r#""board", "access"]"#, r#""board"]"#);
    let added = planted(r#""wire", "utils"]"#, r#""wire", "utils", "extras"]"#)
        + "\n[row.extras]\nsays = \"More.\"\n";
    let exchanged = planted(r#""flow", "landing","#, r#""landing", "flow","#);
    let reworded = planted(
        "The commands, the typed client, and the programs of a pool: its runner, a turn's host and its egress.",
        "The commands, the typed client, and the programs of a pool.",
    );
    let layerless = planted(r#""ports", "domain"]"#, r#""ports"]"#);
    let relayered = planted("Long coordination that keeps state.", "Coordination.");

    assert_eq!(differing(&missing).unwrap(), ["contexts"]);
    assert_eq!(differing(&added).unwrap(), ["rows"]);
    assert_eq!(differing(&exchanged).unwrap(), ["contexts"]);
    assert_eq!(differing(&reworded).unwrap(), ["rows"]);
    assert_eq!(differing(&layerless).unwrap(), ["layers"]);
    assert_eq!(differing(&relayered).unwrap(), ["layers"]);
}

/// Returns the map with the first `text` replaced by `with`: the lists stand at its head.
fn planted(text: &str, with: &str) -> String {
    assert!(MAP.contains(text), "the map holds `{text}`");
    MAP.replacen(text, with, 1)
}
