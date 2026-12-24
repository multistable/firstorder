// SPDX-License-Identifier: Apache-2.0
//! A place that repeats the references of one already compared: compared once where the keywords beside the references are the same too, and in full where they differ.

use super::{KIND, UNCOMPARED, branch};

/// What the check says to do where a shape is lost.
const FIX: &str = "Keep what was published, and add beside it: a new field as optional, or a new type under another name where the field must be required. Or, where the change is meant, end a commit's message with `Shape-Change: <path> <reason>`, the reason naming the release that holds the older shape, or saying that none does.";

/// Two definitions of another contract: an object, and an integer.
const TWO: &str = r#"{ "$defs": { "A": { "type": "object" }, "B": { "type": "integer" } } }
"#;

/// Returns the exit and the lines of the check of the schemas, where `origin/main` holds `files` and the change writes `changed` at `contracts/a.json`.
fn said(name: &str, files: &[(&str, &str)], changed: &str) -> (Option<i32>, Vec<String>) {
    let tree = branch(name, files);
    tree.write("contracts/a.json", changed);
    let said = tree.xtask("schemas");
    let lines = said.out.lines().map(str::to_owned);
    (said.exit, lines.collect())
}

/// A place that repeats the references of one already compared, but with other keywords beside them, is compared in full.
///
/// Scenario: in each, a contract's two fields make the same reference into another contract, and the change keeps them alike:
/// - the first field has a `type` beside its reference and the second nothing, and both come to name an integer where they named an object;
/// - both name the same definition, and the second gains an `anyOf` beside its reference whose reference names no file.
///
/// Expected behavior:
/// - the first is one finding, that the second field's type is now another;
/// - the second is one finding, that the check cannot compare the second field.
#[test]
fn a_place_that_repeats_a_reference_with_other_keywords_beside_it_is_compared_in_full() {
    let typed = r#"{ "type": "object", "properties": { "p1": { "$ref": "kinds.json#/$defs/A", "type": "string" }, "p2": { "$ref": "kinds.json#/$defs/A" } } }
"#;
    let kinds = format!("{{ \"$defs\": {{ {KIND} }} }}\n");
    let twice = r##"{ "type": "object", "properties": { "k1": { "$ref": "kinds.json#/$defs/Kind" }, "k2": { "$ref": "kinds.json#/$defs/Kind" } }, "$defs": { "X": { "type": "string" } } }
"##;
    let gained = twice.replace(
        r#""k2": { "$ref": "kinds.json#/$defs/Kind" }"#,
        r##""k2": { "$ref": "kinds.json#/$defs/Kind", "anyOf": [{ "$ref": "#/$defs/X" }] }"##,
    );

    let retargeted = said(
        "repeated-typed",
        &[("contracts/a.json", typed), ("contracts/kinds.json", TWO)],
        &typed.replace("/A", "/B"),
    );
    let beside = said(
        "repeated-beside",
        &[
            ("contracts/a.json", twice),
            ("contracts/kinds.json", kinds.as_str()),
        ],
        &gained,
    );

    let lost = format!(
        "[OUT-003] contracts/a.json:1: A program that reads the older shape cannot read this one: the shape, `p2` said `type` of `\"object\"`, and says `\"integer\"`. — fix: {FIX}"
    );
    let unfollowed = format!(
        "[OUT-003] contracts/a.json:1: This check cannot compare the shape: the shape, `k2` holds beside its reference `kinds.json#/$defs/Kind` a `anyOf` whose own references name no file, and would be read in `kinds.json`, not in `a.json`. — fix: {UNCOMPARED}"
    );
    assert_eq!(
        [retargeted, beside],
        [(Some(1), vec![lost]), (Some(1), vec![unfollowed])]
    );
}

/// A place that repeats the references of one already compared, with the same keywords beside them, is compared once, so that contracts that refer to each other are compared to an end.
///
/// Scenario:
/// - a contract's two fields each make the same reference into another contract, with nothing beside it, and both come to name an integer where they named an object;
/// - a contract's two fields each refer to a definition of a second contract, which refers back to a definition of the first, which refers to the second again; the change adds an optional field.
///
/// Expected behavior:
/// - the first is one finding, under the first field alone;
/// - the second ends, and is no finding.
#[test]
fn a_place_that_repeats_a_reference_with_the_same_keywords_beside_it_is_compared_once() {
    let bare = r#"{ "type": "object", "properties": { "p1": { "$ref": "kinds.json#/$defs/A" }, "p2": { "$ref": "kinds.json#/$defs/A" } } }
"#;
    let first = r#"{ "type": "object", "properties": { "p1": { "$ref": "b.json#/$defs/P" }, "p2": { "$ref": "b.json#/$defs/P" } }, "$defs": { "Q": { "type": "object", "properties": { "v": { "type": "string" }, "p": { "$ref": "b.json#/$defs/P" } } } } }
"#;
    let second = r#"{ "$defs": { "P": { "type": "object", "properties": { "q": { "$ref": "a.json#/$defs/Q" } } } } }
"#;
    let grown = first.replace(
        r#""properties": { "p1""#,
        r#""properties": { "z": { "type": "string" }, "p1""#,
    );

    let retargeted = said(
        "repeated-bare",
        &[("contracts/a.json", bare), ("contracts/kinds.json", TWO)],
        &bare.replace("/A", "/B"),
    );
    let each_other = said(
        "repeated-each-other",
        &[("contracts/a.json", first), ("contracts/b.json", second)],
        &grown,
    );

    let lost = format!(
        "[OUT-003] contracts/a.json:1: A program that reads the older shape cannot read this one: the shape, `p1` said `type` of `\"object\"`, and says `\"integer\"`. — fix: {FIX}"
    );
    assert_eq!(
        [retargeted, each_other],
        [(Some(1), vec![lost]), (Some(0), Vec::new())]
    );
}
