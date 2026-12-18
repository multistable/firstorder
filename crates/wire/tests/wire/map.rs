// SPDX-License-Identifier: Apache-2.0
// From https://github.com/multistable/kinegraph at
// 5b5990a0c464785b435cd2f6f0dbe5c1eb015454, by The kinegraph Authors, changed.
//! The rows and the contexts of the answer against the map of the workspace.

use firstorder_wire::{Description, generated};
use serde_json::Value;
use toml::Table;

/// The map of the workspace, as the repository holds it.
const MAP: &str = include_str!("../../../map.toml");

/// Each list that both sides state: its name in the answer and in the map, the name of its sections in the map, and the name of its type in the schema.
const LISTS: [(&str, &str, &str); 2] = [("rows", "row", "Row"), ("contexts", "context", "Context")];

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

/// Returns the parts that the answer lists under `list`, in its order, each with the sentence that the schema gives it, or none where a part is in the one and not in the other.
fn answered(list: &str, kind: &str) -> Option<Vec<Stated>> {
    let answer = serde_json::to_value(Description::of("1.2.3")).ok()?;
    let schema: Value = serde_json::from_str(&generated().first()?.text).ok()?;
    let names = answer.get(list)?.as_array()?;
    let cases = schema
        .pointer(&format!("/$defs/{kind}/oneOf"))?
        .as_array()?;
    if cases.len() != names.len() {
        return None;
    }
    names
        .iter()
        .map(|name| {
            let case = cases.iter().find(|case| case.get("const") == Some(name))?;
            let says = case.get("description")?.as_str()?;
            Some((name.as_str()?.to_owned(), says.to_owned()))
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

/// The answer and the map name the same rows and contexts, in one order, and say the same of each.
///
/// Scenario: the description is compared with `crates/map.toml`.
///
/// Expected behavior:
/// - nothing differs;
/// - there are eight rows and four contexts.
#[test]
fn the_answer_and_the_map_agree() {
    assert_eq!(differing(MAP).unwrap(), [""; 0]);
    assert_eq!(answered("rows", "Row").unwrap().len(), 8);
    assert_eq!(answered("contexts", "Context").unwrap().len(), 4);
}

/// A map that says anything else is found.
///
/// Scenario: the map is planted with one fault at a time: a context taken out, a row put in, two contexts exchanged, and another sentence for a row.
///
/// Expected behavior:
/// - each is found in its own list, and in no other.
#[test]
fn a_planted_map_differs() {
    let missing = planted(r#""board", "access"]"#, r#""board"]"#);
    let added = planted(r#""wire", "utils"]"#, r#""wire", "utils", "extras"]"#)
        + "\n[row.extras]\nsays = \"More.\"\n";
    let exchanged = planted(r#"["flow", "landing","#, r#"["landing", "flow","#);
    let reworded = planted("The commands, and the typed client.", "The commands.");

    assert_eq!(differing(&missing).unwrap(), ["contexts"]);
    assert_eq!(differing(&added).unwrap(), ["rows"]);
    assert_eq!(differing(&exchanged).unwrap(), ["contexts"]);
    assert_eq!(differing(&reworded).unwrap(), ["rows"]);
}

/// Returns the map with the first `text` replaced by `with`: the lists stand at its head.
fn planted(text: &str, with: &str) -> String {
    assert!(MAP.contains(text), "the map holds `{text}`");
    MAP.replacen(text, with, 1)
}
