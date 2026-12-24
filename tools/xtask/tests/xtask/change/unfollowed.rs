// SPDX-License-Identifier: Apache-2.0
//! A place of a published shape that the check cannot follow, through any number of references: a newer one is refused, unless the older side holds the same place, equal, and could not follow it either.

use super::{KIND, branch};

/// A field that is an object with `x` and `y`, `x` required, beside a definition that a reference may name.
const OBJECT: &str = r#"{ "type": "object", "properties": { "k": { "type": "object", "properties": { "x": { "type": "string" }, "y": { "type": "string" } }, "required": ["x"] } }, "$defs": { "X": { "type": "string" } } }
"#;

/// What the check says to do where it cannot compare a shape.
const UNCOMPARED: &str = "Write the keyword inside the schema that the reference names, or name its file in each reference inside it, so that each reference is read in the file that holds it.";

/// A place that becomes one that the check cannot follow only after a reference is refused, wherever the reference leads.
///
/// Scenario: each change starts from a contract that the check compares, and makes a place whose keyword, read deeper and holding a reference that names no file, stands beside a reference that leads, through one or more references, to another contract:
/// - the workspace's own permissions contract becomes a local reference, with an `allOf` beside it, to a reference to a contract that is not there;
/// - a field becomes a local reference, with `properties` beside it, to a reference into another contract;
/// - a field becomes a reference into a second contract, already published, whose definition is a local reference with `properties` beside it to a reference into a third;
/// - the receipt's committed answer becomes a local reference, with `properties` beside it, to the organisation's id.
///
/// Expected behavior:
/// - each is one finding, under the contract changed, which says that the check cannot compare the shape, and names the place, the reference and the keyword.
#[test]
fn a_place_that_cannot_be_followed_after_a_reference_is_refused() {
    let kinds = format!("{{ \"$defs\": {{ {KIND} }} }}\n");
    let second = r##"{ "$defs": { "M": { "$ref": "#/$defs/N", "properties": { "q": { "$ref": "#/$defs/W" } } }, "N": { "$ref": "kinds.json#/$defs/Kind" }, "W": { "type": "string" } } }
"##;
    let permissions = include_str!("../../../../../contracts/permissions.json");
    let receipt = include_str!("../../../../../contracts/receipt.json");
    let organisation = include_str!("../../../../../contracts/organisation-id.json");
    let mut aliased: serde_json::Value = serde_json::from_str(receipt).unwrap();
    aliased["$defs"]["Committed"] = serde_json::json!({ "$ref": "#/$defs/Alias", "properties": { "card": { "$ref": "#/$defs/CardId" } } });
    aliased["$defs"]["Alias"] = serde_json::json!({ "$ref": "organisation-id.json" });
    let aliased = format!("{aliased:#}\n");
    let local = OBJECT.replace(
        r#"{ "type": "object", "properties": { "x": { "type": "string" }, "y": { "type": "string" } }, "required": ["x"] }"#,
        r##"{ "$ref": "#/$defs/L", "properties": { "p": { "$ref": "#/$defs/X" } } }"##,
    );
    let local = local.replace(
        r#""$defs": { "X""#,
        r#""$defs": { "L": { "$ref": "kinds.json#/$defs/Kind" }, "X""#,
    );
    let through = OBJECT.replace(
        r#"{ "type": "object", "properties": { "x": { "type": "string" }, "y": { "type": "string" } }, "required": ["x"] }"#,
        r#"{ "$ref": "b.json#/$defs/M" }"#,
    );
    let cases = [
        (
            "hop-permissions",
            ("contracts/permissions.json", permissions),
            r##"{ "$ref": "#/$defs/L", "allOf": [{ "$ref": "#/$defs/S" }], "$defs": { "L": { "$ref": "gone.json" }, "S": { "type": "string" } } }
"##.to_owned(),
            "the shape holds beside its reference `gone.json` a `allOf`",
        ),
        (
            "hop-local",
            ("contracts/a.json", OBJECT),
            local,
            "`k` holds beside its reference `kinds.json#/$defs/Kind` a `properties`",
        ),
        (
            "hop-through",
            ("contracts/a.json", OBJECT),
            through,
            "`k` holds beside its reference `kinds.json#/$defs/Kind` a `properties`",
        ),
        (
            "hop-receipt",
            ("contracts/receipt.json", receipt),
            aliased,
            "`Committed` holds beside its reference `organisation-id.json` a `properties`",
        ),
    ];
    for (name, (path, published), changed, found) in cases {
        let files = [
            (path, published),
            ("contracts/kinds.json", kinds.as_str()),
            ("contracts/b.json", second),
            ("contracts/organisation-id.json", organisation),
        ];
        let tree = branch(name, &files);
        tree.write(path, &changed);

        let said = tree.xtask("schemas");

        let opening = format!("[OUT-003] {path}:1: This check cannot compare the shape: ");
        assert_eq!(
            (said.exit, said.out.lines().count()),
            (Some(1), 1),
            "{name}: {}",
            said.out
        );
        assert!(said.out.starts_with(&opening), "{name}: {}", said.out);
        assert!(said.out.contains(found), "{name}: {}", said.out);
    }
}

/// A place that the check cannot follow, which a change brings in a field, a definition or a keyword that the older side lacks, is refused where it stands.
///
/// Scenario: a published contract holds a field `k`, an object, and a field `l`, a list of objects. Each change adds one place, a reference into another contract with a keyword beside it whose reference names no file:
/// - a field `n` beside `k`;
/// - a definition `N`;
/// - the contract's own `additionalProperties`;
/// - an `additionalProperties` of `k`, with an `allOf` beside its reference;
/// - a field `n` of each item of `l`.
///
/// Expected behavior:
/// - each is one finding, under the contract, which says that the check cannot compare the shape, and names the place, the reference and the keyword.
#[test]
fn a_place_that_a_change_adds_and_the_check_cannot_follow_is_refused() {
    let kinds = format!("{{ \"$defs\": {{ {KIND} }} }}\n");
    let listed = OBJECT.replace(
        r#""properties": { "k""#,
        r#""properties": { "l": { "type": "array", "items": { "type": "object", "properties": { "x": { "type": "string" } } } }, "k""#,
    );
    let tree = branch(
        "added",
        &[
            ("contracts/a.json", listed.as_str()),
            ("contracts/kinds.json", kinds.as_str()),
        ],
    );
    let place = r##"{ "$ref": "kinds.json#/$defs/Kind", "anyOf": [{ "$ref": "#/$defs/X" }] }"##;
    let all = r##"{ "$ref": "kinds.json#/$defs/Kind", "allOf": [{ "$ref": "#/$defs/X" }] }"##;
    let found = |at: &str, key: &str| {
        vec![format!(
            "[OUT-003] contracts/a.json:1: This check cannot compare the shape: {at} holds beside its reference `kinds.json#/$defs/Kind` a `{key}` whose own references name no file, and would be read in `kinds.json`, not in `a.json`. — fix: {UNCOMPARED}"
        )]
    };
    let cases = [
        (
            r#""properties": { "l""#,
            format!(r#""properties": {{ "n": {place}, "l""#),
            found("the shape, `n`", "anyOf"),
        ),
        (
            r#""$defs": { "X""#,
            format!(r#""$defs": {{ "N": {place}, "X""#),
            found("the shape, `N`", "anyOf"),
        ),
        (
            r#"{ "type": "object", "properties": { "l""#,
            format!(
                r#"{{ "type": "object", "additionalProperties": {place}, "properties": {{ "l""#
            ),
            found("the shape, each of it", "anyOf"),
        ),
        (
            r#""required": ["x"] }"#,
            format!(r#""required": ["x"], "additionalProperties": {all} }}"#),
            found("the shape, `k`, each of it", "allOf"),
        ),
        (
            r#""items": { "type": "object", "properties": { "x""#,
            format!(r#""items": {{ "type": "object", "properties": {{ "n": {place}, "x""#),
            found("the shape, `l`, each of it, `n`", "anyOf"),
        ),
    ];

    let said: Vec<_> = cases
        .iter()
        .map(|(published, changed, _)| {
            assert!(listed.contains(published), "{published}");
            tree.write("contracts/a.json", &listed.replace(published, changed));
            let said = tree.xtask("schemas");
            let lines = said.out.lines().map(str::to_owned);
            (said.exit, lines.collect::<Vec<_>>())
        })
        .collect();

    let due: Vec<_> = cases
        .into_iter()
        .map(|(_, _, found)| (Some(1), found))
        .collect();
    assert_eq!(said, due);
}

/// A place that reads the same on both sides is refused where only the newer side cannot follow it, though the change that makes it so is to another contract.
///
/// Scenario: a contract's field `k` refers to a definition `M` of a second contract, a reference to its sibling `N` with `properties` beside it whose reference names no file. `N` is written inline. The change rewrites `N` alone, as a reference to an equal definition of a third contract, and leaves the first contract as it was, in two forms of the first contract:
/// - a field `k` of a contract that holds a definition beside it;
/// - the one field `k` of a contract with nothing else.
///
/// Expected behavior:
/// - each is one finding, under the first contract, which names `k`, the reference into the third contract and the keyword; the second contract, whose `N` only became an equal reference, is none.
#[test]
fn a_standing_place_that_another_contract_makes_one_the_check_cannot_follow_is_refused() {
    let kinds = format!("{{ \"$defs\": {{ {KIND} }} }}\n");
    let second = |n: &str| {
        format!(
            r##"{{ "$defs": {{ "M": {{ "$ref": "#/$defs/N", "properties": {{ "q": {{ "$ref": "#/$defs/W" }} }} }}, {n}, "W": {{ "type": "string" }} }} }}
"##
        )
    };
    let inline = second(&KIND.replace(r#""Kind":"#, r#""N":"#));
    let referred = second(r#""N": { "$ref": "kinds.json#/$defs/Kind" }"#);
    let beside = OBJECT.replace(
        r#"{ "type": "object", "properties": { "x": { "type": "string" }, "y": { "type": "string" } }, "required": ["x"] }"#,
        r#"{ "$ref": "b.json#/$defs/M" }"#,
    );
    let alone = r#"{ "type": "object", "properties": { "k": { "$ref": "b.json#/$defs/M" } } }
"#;
    let firsts = [
        ("standing-beside", beside.as_str()),
        ("standing-alone", alone),
    ];

    let said: Vec<_> = firsts
        .iter()
        .map(|(name, first)| {
            let files = [
                ("contracts/a.json", *first),
                ("contracts/b.json", inline.as_str()),
                ("contracts/kinds.json", kinds.as_str()),
            ];
            let tree = branch(name, &files);
            tree.write("contracts/b.json", &referred);
            let said = tree.xtask("schemas");
            let lines = said.out.lines().map(str::to_owned);
            (*name, said.exit, lines.collect::<Vec<_>>())
        })
        .collect();

    let found = format!(
        "[OUT-003] contracts/a.json:1: This check cannot compare the shape: the shape, `k` holds beside its reference `kinds.json#/$defs/Kind` a `properties` whose own references name no file, and would be read in `kinds.json`, not in `b.json`. — fix: {UNCOMPARED}"
    );
    let due: Vec<_> = firsts
        .iter()
        .map(|(name, _)| (*name, Some(1), vec![found.clone()]))
        .collect();
    assert_eq!(said, due);
}

/// A place that the check cannot follow, published before, is no finding for a change that leaves it as it was, and is refused by one that alters it.
///
/// Scenario: a contract whose field refers to another contract, with an `anyOf` beside the reference whose reference names no file, stands on `main`. One change adds an optional field beside it, and nothing else; another points the `anyOf`'s reference at another definition of the same file.
///
/// Expected behavior:
/// - the change that only grows the contract is no finding;
/// - the change that alters the place is one finding, which names it.
#[test]
fn a_standing_place_that_cannot_be_followed_is_refused_only_where_a_change_alters_it() {
    let standing = r##"{ "type": "object", "properties": { "k": { "$ref": "kinds.json#/$defs/Kind", "anyOf": [{ "$ref": "#/$defs/X" }] } }, "$defs": { "X": { "type": "string" }, "Y": { "type": "string" } } }
"##;
    let kinds = format!("{{ \"$defs\": {{ {KIND} }} }}\n");
    let files = [
        ("contracts/a.json", standing),
        ("contracts/kinds.json", kinds.as_str()),
    ];
    let said = |name: &str, changed: &str| {
        let tree = branch(name, &files);
        tree.write("contracts/a.json", changed);
        let said = tree.xtask("schemas");
        (said.exit, said.out)
    };
    let grown = standing.replace(
        r#""properties": { "k""#,
        r#""properties": { "z": { "type": "string" }, "k""#,
    );
    let altered = standing.replace(
        r##"[{ "$ref": "#/$defs/X" }]"##,
        r##"[{ "$ref": "#/$defs/Y" }]"##,
    );

    let (grown, altered) = (
        said("standing-grown", &grown),
        said("standing-altered", &altered),
    );

    assert_eq!(grown, (Some(0), String::new()));
    let (exit, out) = altered;
    assert_eq!((exit, out.lines().count()), (Some(1), 1), "{out}");
    let named = "`k` holds beside its reference `kinds.json#/$defs/Kind` a `anyOf`";
    assert!(out.contains(named), "{out}");
}
