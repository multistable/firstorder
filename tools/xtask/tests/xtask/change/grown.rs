// SPDX-License-Identifier: Apache-2.0
//! A published shape compared through its references: each read as what it names, in its own file or in another contract, and what stands beside it.

use super::{KIND, SCHEMA, branch, commit};

/// A reference is read as what it names, in its own file or in another contract of the folder, so that a reference to an equal schema is no change.
///
/// Scenario: each change starts from a schema whose `Kind` is written inline. `Kind` becomes a reference to a `Kind` of another contract, the same, and then without the value `b`; then a reference to a contract that is not there, and one to a definition of its own file that is not there.
///
/// Expected behavior:
/// - the reference to the same schema is no finding;
/// - the one without `b` is refused as the same narrowing written inline is, word for word, with the fix that `explain OUT-003` gives;
/// - each reference that names nothing is one finding, which names the reference.
#[test]
fn a_reference_is_compared_as_what_it_names() {
    let path = "contracts/a.json";
    let inline = KIND;
    let kinds = |kind: &str| format!("{{ \"$defs\": {{ {kind} }} }}\n");
    let referred =
        |to: &str| SCHEMA.replace(inline, &format!("\"Kind\": {{ \"$ref\": \"{to}\" }}"));
    let narrowed = inline.replace(", \"b\": \"Two.\"", "");
    let said = |schema: &str, kind: &str| {
        let tree = branch("referred", &[(path, SCHEMA)]);
        tree.write(path, schema);
        tree.write("contracts/kinds.json", &kinds(kind));
        let said = tree.xtask("schemas");
        (said.exit, said.out)
    };

    let same = said(&referred("kinds.json#/$defs/Kind"), inline);
    let fewer = said(&referred("kinds.json#/$defs/Kind"), &narrowed);
    let written = said(&SCHEMA.replace(inline, &narrowed), inline);
    let nowhere = said(&referred("gone.json"), inline);
    let unnamed = said(&referred("#/$defs/Gone"), inline);
    let explained = branch("explained", &[]);

    assert_eq!(same, (Some(0), String::new()));
    assert_eq!(fewer.0, Some(1));
    assert_eq!(fewer, written);
    explained.says_explained(&fewer.1, "[OUT-003]", "OUT-003");
    assert!(
        fewer.1.contains("`Kind` no longer knows the value `b`"),
        "{}",
        fewer.1
    );
    for (reference, (exit, out)) in [("gone.json", nowhere), ("#/$defs/Gone", unnamed)] {
        let opening = "[OUT-003] contracts/a.json:1: A program that reads the older shape cannot read this one: the shape, `Kind` refers to ";
        assert_eq!(exit, Some(1), "{out}");
        let named = format!("`{reference}`, which names no schema");
        let one = out.starts_with(opening) && out.lines().count() == 1;
        assert!(one && out.contains(&named), "{out}");
    }
}

/// What stands beside a reference that both sides make alike is compared, though what the reference names is compared where it stands.
///
/// Scenario: each schema is changed in one way, beside a reference that it keeps: a root that is a reference beside its definitions, as `serve-sayings.json`'s is, loses a known value of a definition; a schema that refers to itself loses one in place; a known value beside a reference is taken away; a type beside one is widened; a `required` beside one is taken away; and two places make the same pair of references, the second narrowed beside it.
///
/// Expected behavior:
/// - each change is one finding, which says what was taken.
#[test]
fn a_loss_beside_a_reference_kept_alike_is_found() {
    let cases = [
        (
            "kept-root",
            r##"{ "$ref": "#/$defs/Saying", "$defs": { "Saying": { "type": "object", "properties": { "said": { "type": "string", "x-known-values": { "a": "One.", "b": "Two." } } }, "required": ["said"] } } }"##,
            ", \"b\": \"Two.\"",
            "",
            "`said` no longer knows the value `b`",
        ),
        (
            "kept-self",
            r##"{ "$ref": "#/$defs/Node", "$defs": { "Node": { "type": "object", "properties": { "v": { "type": "string", "x-known-values": { "a": "One.", "b": "Two." } }, "next": { "$ref": "#/$defs/Node" } } } } }"##,
            ", \"b\": \"Two.\"",
            "",
            "`v` no longer knows the value `b`",
        ),
        (
            "kept-beside",
            r##"{ "type": "object", "properties": { "k": { "$ref": "#/$defs/K", "x-known-values": { "a": "One.", "b": "Two." } } }, "$defs": { "K": { "type": "string" } } }"##,
            ", \"b\": \"Two.\"",
            "",
            "`k` no longer knows the value `b`",
        ),
        (
            "kept-type",
            r##"{ "type": "object", "properties": { "k": { "$ref": "#/$defs/K", "type": "string" } }, "$defs": { "K": { "minLength": 1 } } }"##,
            "\"type\": \"string\" }",
            "\"type\": [\"string\", \"null\"] }",
            "`k` said `type` of `\"string\"`",
        ),
        (
            "kept-required",
            r##"{ "type": "object", "properties": { "o": { "$ref": "#/$defs/O", "required": ["x"] } }, "$defs": { "O": { "type": "object" } } }"##,
            ", \"required\": [\"x\"]",
            "",
            "`o` no longer says `required`",
        ),
        (
            "kept-pair",
            r##"{ "type": "object", "properties": { "a": { "$ref": "#/$defs/Old" }, "b": { "$ref": "#/$defs/Old", "maxLength": 50 } }, "$defs": { "Old": { "type": "string" }, "New": { "type": "string" } } }"##,
            "/Old\" }, \"b\": { \"$ref\": \"#/$defs/Old\", \"maxLength\": 50",
            "/New\" }, \"b\": { \"$ref\": \"#/$defs/New\", \"maxLength\": 5",
            "`b` said `maxLength` of `50`, and says `5`",
        ),
    ];
    for (name, schema, was, is, found) in cases {
        let tree = branch(name, &[("contracts/a.json", schema)]);
        tree.write("contracts/a.json", &schema.replace(was, is));

        let said = tree.xtask("schemas");

        assert!(schema.contains(was), "{name}");
        assert_eq!(
            (said.exit, said.out.lines().count()),
            (Some(1), 1),
            "{name}: {}",
            said.out
        );
        assert!(said.out.contains(found), "{name}: {}", said.out);
    }
}

/// The contract of `serve`'s sayings, whose root is a reference beside its definitions, is compared whole.
///
/// Scenario: the committed contract loses the known value `standing_by`, and its case `listening` loses the field `address`, which it required.
///
/// Expected behavior:
/// - three findings: the value, the field, and that a saying may now lack it.
#[test]
fn the_sayings_contract_is_compared_beneath_its_root_reference() {
    let path = "contracts/serve-sayings.json";
    let committed = include_str!("../../../../../contracts/serve-sayings.json");
    let tree = branch("sayings", &[(path, committed)]);
    let mut narrowed: serde_json::Value = serde_json::from_str(committed).unwrap();
    let said = &mut narrowed["$defs"]["Saying"]["properties"]["said"]["x-known-values"];
    said.as_object_mut().unwrap().remove("standing_by");
    let listening = &mut narrowed["$defs"]["Saying.listening"];
    listening["properties"]
        .as_object_mut()
        .unwrap()
        .remove("address");
    listening["required"] = serde_json::json!([]);
    tree.write(path, &format!("{narrowed:#}\n"));

    let said = tree.xtask("schemas");

    assert_eq!(
        (said.exit, said.out.lines().count()),
        (Some(1), 3),
        "{}",
        said.out
    );
    for found in [
        "no longer knows the value `standing_by`",
        "`address` is gone",
        "may now lack \"address\"",
    ] {
        assert!(said.out.contains(found), "{found}: {}", said.out);
    }
}

/// A schema that refers to itself is compared once, under a new name as under its own.
///
/// Scenario: a root that refers to `A`, whose `next` refers to `A` again, comes to refer to `B`, the same as `A` but for a known value taken away, whose `next` refers to `B`.
///
/// Expected behavior:
/// - one finding, which names the value, and the comparison ends.
#[test]
fn a_schema_that_refers_to_itself_is_compared_once() {
    let node = |name: &str, values: &str| {
        format!(
            r##""{name}": {{ "type": "object", "properties": {{ "v": {{ "type": "string", "x-known-values": {{ {values} }} }}, "next": {{ "$ref": "#/$defs/{name}" }} }} }}"##
        )
    };
    let both = r#""a": "One.", "b": "Two.""#;
    let was = format!(
        r##"{{ "$ref": "#/$defs/A", "$defs": {{ {} }} }}"##,
        node("A", both)
    );
    let is = format!(
        r##"{{ "$ref": "#/$defs/B", "$defs": {{ {}, {} }} }}"##,
        node("A", both),
        node("B", r#""a": "One.""#)
    );
    let tree = branch("renamed-self", &[("contracts/a.json", &was)]);
    tree.write("contracts/a.json", &is);

    let said = tree.xtask("schemas");

    assert_eq!(
        (said.exit, said.out.lines().count()),
        (Some(1), 1),
        "{}",
        said.out
    );
    assert!(
        said.out.contains("`v` no longer knows the value `b`"),
        "{}",
        said.out
    );
}

/// The keywords beside a reference are read over those of what it names, and a reference that leads only to references is refused.
///
/// Scenario: `Kind` becomes a reference to the same `Kind` of another contract, with its known values written beside the reference, `b` left out; then a reference to a definition that refers back to `Kind`.
///
/// Expected behavior:
/// - the first is one finding, that `Kind` no longer knows `b`;
/// - the second is one finding, which says that the reference leads through more than 32 references in a row.
#[test]
fn a_keyword_beside_a_reference_is_read_over_what_it_names() {
    let path = "contracts/a.json";
    let said = |kind: &str| {
        let tree = branch("over", &[(path, SCHEMA)]);
        tree.write(path, &SCHEMA.replace(KIND, kind));
        tree.write(
            "contracts/kinds.json",
            &format!("{{ \"$defs\": {{ {KIND} }} }}\n"),
        );
        let said = tree.xtask("schemas");
        (said.exit, said.out)
    };

    let over =
        said(r#""Kind": { "$ref": "kinds.json#/$defs/Kind", "x-known-values": { "a": "One." } }"#);
    let round = said(r##""Kind": { "$ref": "#/$defs/Back" }, "Back": { "$ref": "#/$defs/Kind" }"##);

    assert_eq!((over.0, over.1.lines().count()), (Some(1), 1), "{}", over.1);
    assert!(
        over.1.contains("`Kind` no longer knows the value `b`"),
        "{}",
        over.1
    );
    assert_eq!(
        (round.0, round.1.lines().count()),
        (Some(1), 1),
        "{}",
        round.1
    );
    assert!(
        round
            .1
            .contains("`#/$defs/Back`, through more than 32 references in a row"),
        "{}",
        round.1
    );
}

/// A keyword beside a reference to another contract, whose own references name no file, is not compared, since following the reference would read them in the other file.
///
/// Scenario: `Kind` becomes a reference to the same `Kind` of another contract with an `anyOf` beside it, whose reference names no file; then whose reference names its file.
///
/// Expected behavior:
/// - the first is one finding, which says that the check cannot compare the shape, names the place and the keyword, and says to write the keyword where its references are read in their own file;
/// - the second is none.
#[test]
fn a_reference_that_would_be_read_in_another_file_is_not_compared() {
    let path = "contracts/a.json";
    let inline = KIND;
    let said = |inner: &str| {
        let tree = branch("beside", &[(path, SCHEMA)]);
        let kind = format!(
            "\"Kind\": {{ \"$ref\": \"kinds.json#/$defs/Kind\", \"anyOf\": [{{ \"$ref\": \"{inner}\" }}] }}"
        );
        tree.write(path, &SCHEMA.replace(inline, &kind));
        tree.write(
            "contracts/kinds.json",
            &format!("{{ \"$defs\": {{ {inline} }} }}\n"),
        );
        let said = tree.xtask("schemas");
        (said.exit, said.out)
    };

    let (exit, out) = said("#/$defs/Kind");

    let opening = "[OUT-003] contracts/a.json:1: This check cannot compare the shape: the shape, `Kind` holds beside its reference `kinds.json#/$defs/Kind` a `anyOf` whose own references name no file";
    assert_eq!(exit, Some(1), "{out}");
    let one = out.starts_with(opening) && out.lines().count() == 1;
    let fix = "Write the keyword inside the schema that the reference names";
    assert!(one && out.contains(fix), "{out}");
    assert_eq!(said("kinds.json#/$defs/Kind"), (Some(0), String::new()));
}

/// A contract whose reference to another contract comes to name less is judged under its own path, and only its own trailer excuses it.
///
/// Scenario: `a.json` keeps its reference to `kinds.json`'s `Kind`; in one change `kinds.json` takes a known value from `Kind`, and in another it takes `Kind` away; each commit says the change of `kinds.json` alone.
///
/// Expected behavior:
/// - each is one finding, under `a.json`: that its field no longer knows the value, and that its reference names no schema.
#[test]
fn a_reference_to_another_contract_is_judged_under_the_file_that_makes_it() {
    let referring =
        r#"{ "type": "object", "properties": { "k": { "$ref": "kinds.json#/$defs/Kind" } } }"#;
    let kinds = format!("{{ \"$defs\": {{ {KIND} }} }}\n");
    let cases = [
        (
            "named-narrowed",
            kinds.replace(", \"b\": \"Two.\"", ""),
            "`k` no longer knows the value `b`",
        ),
        (
            "named-gone",
            "{ \"$defs\": {} }\n".to_owned(),
            "`k` refers to `kinds.json#/$defs/Kind`, which names no schema",
        ),
    ];
    for (name, changed, found) in cases {
        let files = [
            ("contracts/a.json", referring),
            ("contracts/kinds.json", kinds.as_str()),
        ];
        let tree = branch(name, &files);
        tree.write("contracts/kinds.json", &changed);
        commit(
            &tree,
            "narrow\n\nShape-Change: contracts/kinds.json no release holds it\n",
        );

        let said = tree.xtask("schemas");

        assert_eq!(
            (said.exit, said.out.lines().count()),
            (Some(1), 1),
            "{name}: {}",
            said.out
        );
        assert!(
            said.out.starts_with("[OUT-003] contracts/a.json:1:"),
            "{name}: {}",
            said.out
        );
        assert!(said.out.contains(found), "{name}: {}", said.out);
    }
}

/// A newer place that the check cannot follow is refused, unless the older side holds the same place, equal, and could not follow it either, so that a run on `main` judges nothing.
///
/// Scenario: a contract whose field refers to another contract with an `anyOf` beside the reference, whose reference names no file, is added by a change; then the same contract stands on `main`, and a change writes only a source file.
///
/// Expected behavior:
/// - the added contract is one finding, under its own path, which says that the check cannot compare the shape and names the place;
/// - the change that writes only a source file is no finding.
#[test]
fn an_unfollowable_place_is_refused_by_the_change_that_writes_it_alone() {
    let unfollowable = r##"{ "type": "object", "properties": { "k": { "$ref": "kinds.json#/$defs/Kind", "anyOf": [{ "$ref": "#/$defs/X" }] } }, "$defs": { "X": { "type": "string" } } }
"##;
    let kinds = format!("{{ \"$defs\": {{ {KIND} }} }}\n");
    let added = branch("unfollowable-added", &[("contracts/kinds.json", &kinds)]);
    added.write("contracts/a.json", unfollowable);
    let standing = branch(
        "unfollowable-standing",
        &[
            ("contracts/a.json", unfollowable),
            ("contracts/kinds.json", &kinds),
        ],
    );
    standing.write("src/other.rs", "// another change\n");

    let (added, standing) = (added.xtask("schemas"), standing.xtask("schemas"));

    let opening = "[OUT-003] contracts/a.json:1: This check cannot compare the shape: the shape, `k` holds beside its reference `kinds.json#/$defs/Kind` a `anyOf`";
    assert_eq!(
        (added.exit, added.out.lines().count()),
        (Some(1), 1),
        "{}",
        added.out
    );
    assert!(added.out.starts_with(opening), "{}", added.out);
    assert_eq!((standing.exit, standing.out.as_str()), (Some(0), ""));
}

/// Each keyword that the comparison reads deeper is refused beside a reference to another contract where its own references name no file.
///
/// Scenario: for each of `$defs`, `additionalProperties`, `allOf`, `anyOf`, `items`, `oneOf` and `properties`, a change adds a contract whose field refers to another contract with that keyword beside the reference, holding a reference that names no file.
///
/// Expected behavior:
/// - each is one finding, which names its keyword.
#[test]
fn each_keyword_read_deeper_is_refused_beside_a_reference_to_another_contract() {
    let local = r##"{ "$ref": "#/$defs/X" }"##;
    let kinds = format!("{{ \"$defs\": {{ {KIND} }} }}\n");
    let keywords = [
        ("$defs", format!("{{ \"Y\": {local} }}")),
        ("additionalProperties", local.to_owned()),
        ("allOf", format!("[{local}]")),
        ("anyOf", format!("[{local}]")),
        ("items", local.to_owned()),
        ("oneOf", format!("[{local}]")),
        ("properties", format!("{{ \"p\": {local} }}")),
    ];
    for (keyword, value) in keywords {
        let name = format!("deeper-{}", keyword.trim_start_matches('$'));
        let tree = branch(&name, &[("contracts/kinds.json", &kinds)]);
        tree.write(
            "contracts/a.json",
            &format!(
                r#"{{ "type": "object", "properties": {{ "k": {{ "$ref": "kinds.json#/$defs/Kind", "{keyword}": {value} }} }}, "$defs": {{ "X": {{ "type": "string" }} }} }}"#
            ),
        );

        let said = tree.xtask("schemas");

        let named = format!("a `{keyword}` whose own references name no file");
        assert_eq!(
            (said.exit, said.out.lines().count()),
            (Some(1), 1),
            "{keyword}: {}",
            said.out
        );
        assert!(said.out.contains(&named), "{keyword}: {}", said.out);
    }
}

/// The published permissions are compared one by one, as known values are, so that a permission added is growth.
///
/// Scenario: each change starts from the workspace's own `contracts/permissions.json`. `card.fly` is added, to its known values and to `x-permissions`; then `card.read` is taken from `x-permissions` alone; then what it says of `card.read` changes.
///
/// Expected behavior:
/// - the permission added is no finding;
/// - the one taken away and the one changed are each one finding, which names the permission.
#[test]
fn a_permission_added_is_growth_and_one_taken_or_changed_is_refused() {
    let path = "contracts/permissions.json";
    let published = include_str!("../../../../../contracts/permissions.json");
    let said = |name: &str, change: &dyn Fn(&mut serde_json::Value)| {
        let mut schema: serde_json::Value = serde_json::from_str(published).unwrap();
        change(&mut schema);
        let tree = branch(name, &[(path, published)]);
        tree.write(path, &format!("{schema:#}\n"));
        let said = tree.xtask("schemas");
        (said.exit, said.out)
    };
    let facts =
        serde_json::json!({ "personal": false, "configuration": false, "by_relation": false });

    let added = said("permission-added", &|schema| {
        schema["x-known-values"]["card.fly"] = "Fly a card.".into();
        schema["x-permissions"]["card.fly"] = facts.clone();
    });
    let taken = said("permission-taken", &|schema| {
        schema["x-permissions"]
            .as_object_mut()
            .unwrap()
            .remove("card.read");
    });
    let changed = said("permission-changed", &|schema| {
        schema["x-permissions"]["card.read"]["personal"] = true.into();
    });

    assert_eq!(added, (Some(0), String::new()));
    let named = [
        (taken, "no longer publishes the permission `card.read`"),
        (changed, "said of the permission `card.read`"),
    ];
    for ((exit, out), named) in named {
        assert_eq!((exit, out.lines().count()), (Some(1), 1), "{out}");
        assert!(out.contains(named), "{out}");
    }
}
