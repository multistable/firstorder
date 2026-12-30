// SPDX-License-Identifier: Apache-2.0
//! What a field of an object states before any contract is written: of a spec's, what it is for and where its default comes from; and of any, no name that Terraform reserves. And which fields the contracts mark, as the server's own or as fixed when the object is made.

use firstorder_wire::object::unstated;
use firstorder_wire::{Generated, generated};
use serde_json::{Map, Value, json};

use crate::contracts::{BOARDS, schema};

/// Returns what the contract of a board owes once `plant` has changed it.
fn planted(plant: impl FnOnce(&mut Value)) -> Vec<String> {
    let mut root = schema(BOARDS);
    plant(&mut root);
    unstated(&[Generated {
        path: "contracts/boards.json",
        text: root.to_string(),
    }])
}

/// Returns the fields of a board's spec in `root`, to change.
fn spec(root: &mut Value) -> &mut Map<String, Value> {
    root["$defs"]["BoardSpec"]["properties"]
        .as_object_mut()
        .unwrap()
}

/// Every contract states what each field of its objects must, and so the contracts are written.
///
/// Scenario: the contracts are written, and judged.
///
/// Expected behavior:
/// - a board's contract is among them, and names where the default of each of its spec's six fields comes from;
/// - no field owes anything.
#[test]
fn the_contract_of_a_board_states_what_each_field_must() {
    let files = generated();

    let boards = files
        .iter()
        .find(|file| file.path == "contracts/boards.json")
        .map(|file| schema(&file.text));
    let mut boards = boards.unwrap();
    let from: Vec<&Value> = spec(&mut boards)
        .values()
        .map(|field| &field["x-default-from"])
        .collect();
    assert_eq!(from, [&json!("binary"); 6]);
    assert_eq!(unstated(&files), Vec::<String>::new());
}

/// A field of a spec that does not say what it is for, that does not say where its default comes from, or that names a source that the program does not know, is found, each for its own fault alone; and so is a spec whose fields cannot be read.
///
/// Scenario: a board's contract is planted with one fault at a time: `hidden` with no description, and with one of spaces alone; `columns` with no source of its default; `types` with the source `nowhere`; and a `spec` that refers to no definition, and to one that the contract does not hold.
///
/// Expected behavior:
/// - each is found once, by OUT-004, at the contract, with its own sentence and its fix, and nothing else is.
#[test]
fn a_spec_field_that_does_not_state_its_purpose_or_its_default_is_found() {
    let found = [
        planted(|root| {
            root["$defs"]["BoardSpec"]["properties"]["hidden"]
                .as_object_mut()
                .unwrap()
                .remove("description");
        }),
        planted(|root| spec(root)["hidden"]["description"] = json!(" \n")),
        planted(|root| {
            spec(root)["columns"]
                .as_object_mut()
                .unwrap()
                .remove("x-default-from");
        }),
        planted(|root| spec(root)["types"]["x-default-from"] = json!("nowhere")),
        planted(|root| root["$defs"]["Board"]["properties"]["spec"] = json!({"type": "object"})),
        planted(|root| {
            root["$defs"]["Board"]["properties"]["spec"]["$ref"] = json!("#/$defs/Missing");
        }),
    ];

    let silent = "[OUT-004] contracts/boards.json:1: `Board`'s spec field `hidden` does not say what it is for. — fix: Give the field a doc comment of one sentence or more.";
    let unread = "[OUT-004] contracts/boards.json:1: `Board`'s `spec` names no definition of its contract, so its fields cannot be judged. — fix: Give the spec a type of its own, whose definition the contract holds.";
    assert_eq!(
        found,
        [
            [silent],
            [silent],
            [
                "[OUT-004] contracts/boards.json:1: `Board`'s spec field `columns` does not say where its default comes from. — fix: Give the field `x-default-from`, one of the sources that `Source` lists."
            ],
            [
                "[OUT-004] contracts/boards.json:1: `Board`'s spec field `types` takes its default from \"nowhere\", which is no source that the program knows. — fix: Name in `x-default-from` one of the sources that `Source` lists."
            ],
            [unread],
            [unread],
        ]
    );
}

/// A field that a client must give owes no source of a default, since it has none, and owes what it is for all the same.
///
/// Scenario: a board's contract is planted with a spec that requires its `columns`, which then has no source of its default; and then with no description of it either.
///
/// Expected behavior:
/// - the first owes nothing;
/// - the second is found once, by OUT-004, for the description alone.
#[test]
fn a_spec_field_that_a_client_must_give_owes_no_default() {
    let require = |root: &mut Value, lost: &[&str]| {
        root["$defs"]["BoardSpec"]["required"] = json!(["columns"]);
        let columns = spec(root)["columns"].as_object_mut().unwrap();
        for field in lost {
            columns.remove(*field).unwrap();
        }
    };

    let none = planted(|root| require(root, &["x-default-from"]));
    let silent = planted(|root| require(root, &["x-default-from", "description"]));

    assert_eq!(none, Vec::<String>::new());
    assert_eq!(
        silent,
        [
            "[OUT-004] contracts/boards.json:1: `Board`'s spec field `columns` does not say what it is for. — fix: Give the field a doc comment of one sentence or more."
        ]
    );
}

/// A field that takes a name that Terraform reserves in a resource is found, of the spec and of the object alike.
///
/// Scenario: for each of the seven names that Terraform reserves, a board's contract is planted with a field of that name in its spec, which is `hidden` whole, and then with one on the object.
///
/// Expected behavior:
/// - each is found once, by OUT-005, at the contract, by its name, and nothing else is.
#[test]
fn a_field_that_takes_a_name_that_terraform_reserves_is_found() {
    for name in [
        "provider",
        "provisioner",
        "connection",
        "count",
        "for_each",
        "depends_on",
        "lifecycle",
    ] {
        let in_spec = planted(|root| {
            let hidden = spec(root)["hidden"].clone();
            spec(root).insert(name.to_owned(), hidden);
        });
        let on_object = planted(|root| {
            root["$defs"]["Board"]["properties"][name] = json!({"type": "integer"});
        });

        let said = [format!(
            "[OUT-005] contracts/boards.json:1: `Board`'s field `{name}` takes a name that Terraform reserves in a resource. — fix: Give the field another name."
        )];
        assert_eq!(in_spec, said, "{name}");
        assert_eq!(on_object, said, "{name}");
    }
}

/// Returns the marks that the fields of `shape` carry, in the order of the fields, each with its field's name.
fn marks(shape: &Value) -> Vec<(String, &'static str)> {
    let mut found = Vec::new();
    for (name, field) in shape["properties"].as_object().unwrap() {
        for mark in ["readOnly", "writeOnly", "x-fixed"] {
            if field.get(mark) == Some(&json!(true)) {
                found.push((name.clone(), mark));
            }
        }
    }
    found
}

/// Returns each object that a contract holds, as its root or as a definition, with the contract's path, the object's name, the object itself and its spec. An object is found by its field `spec`, so that a new collection is read once a contract holds it.
fn objects() -> Vec<(&'static str, String, Value, Value)> {
    let mut found = Vec::new();
    for file in generated() {
        let root = schema(&file.text);
        let title = root["title"].as_str().unwrap_or_default();
        let definitions = root["$defs"].as_object().into_iter().flatten();
        let named = definitions.map(|(name, shape)| (name.as_str(), shape));
        for (name, object) in std::iter::once((title, &root)).chain(named) {
            let Some(spec) = object.pointer("/properties/spec/$ref") else {
                continue;
            };
            let spec = root.pointer(spec.as_str().unwrap().trim_start_matches('#'));
            let spec = spec.unwrap().clone();
            found.push((file.path, name.to_owned(), object.clone(), spec));
        }
    }
    found
}

/// Each field that a client must give of an object is listed here by hand, so that no field of a spec is made required, and so without a default, unseen.
///
/// Scenario: the contracts are written, and the spec of each object that one of them holds is read for the fields that it requires.
///
/// Expected behavior:
/// - a tag's spec requires what the tag means, and nothing else;
/// - no other object's spec requires a field.
#[test]
fn each_field_that_a_client_must_give_is_listed() {
    let required: Vec<(String, Value)> = objects()
        .into_iter()
        .filter_map(|(_, name, _, spec)| Some((name, spec.get("required")?.clone())))
        .collect();

    assert_eq!(required, [("Tag".to_owned(), json!(["means"]))]);
}

/// Every object's contract says which of its fields are the server's own, and which fields, its own or its spec's, are fixed when the object is made.
///
/// Scenario: the contracts are written, and each object that one of them holds, as its root or as a definition, is read for its fields' marks and for those of its spec's fields. The marks of a new collection's spec are added to the list that the test ends on, as the mark of a board's `prefix` stands there.
///
/// Expected behavior:
/// - each object marks its `id` as `x-fixed`, its `etag`, `generation`, `defaults` and `status` as `readOnly`, and no other field of its own;
/// - the objects are `Board`, whose spec marks its `prefix` as `x-fixed` and nothing else, and `Settings` and `Tag`, whose specs mark nothing: each is defined under its collection's name.
#[test]
fn the_contract_says_which_fields_are_the_servers_and_which_are_fixed() {
    let mut specs = Vec::new();
    for (path, name, object, spec) in objects() {
        let own = [
            ("id", "x-fixed"),
            ("etag", "readOnly"),
            ("generation", "readOnly"),
            ("defaults", "readOnly"),
            ("status", "readOnly"),
        ];
        assert_eq!(
            marks(&object),
            own.map(|(name, mark)| (name.to_owned(), mark)),
            "{path}"
        );
        specs.push((path, name, marks(&spec)));
    }

    assert_eq!(
        specs,
        [
            (
                "contracts/boards.json",
                "Board".to_owned(),
                vec![("prefix".to_owned(), "x-fixed")]
            ),
            ("contracts/settings.json", "Settings".to_owned(), vec![]),
            ("contracts/tags.json", "Tag".to_owned(), vec![]),
        ]
    );
}

/// An object is judged under whatever name a contract defines it, as an answer or a page may name one, and one that is a contract itself is judged by its title.
///
/// Scenario: a contract of an answer whose `result` refers to a definition `Held`, a board's with a spec field `columns` that does not say where its default comes from; and that board as a contract of its own, titled `Alone`.
///
/// Expected behavior:
/// - each is found once, by OUT-004, at its own contract, the first with the kind `Held` and the second with the kind `Alone`.
#[test]
fn an_object_that_an_answer_holds_is_judged() {
    let mut definitions = schema(BOARDS)["$defs"].take();
    let board = definitions["Board"].take();
    definitions.as_object_mut().unwrap().remove("Board");
    definitions["BoardSpec"]["properties"]["columns"]
        .as_object_mut()
        .unwrap()
        .remove("x-default-from");
    let mut alone = board.clone();
    alone["title"] = json!("Alone");
    alone["$defs"] = definitions.clone();
    definitions["Held"] = board;
    let answer = json!({
        "title": "Answered",
        "properties": {"result": {"$ref": "#/$defs/Held"}},
        "$defs": definitions,
    });

    let found = unstated(&[
        Generated {
            path: "contracts/board-answer.json",
            text: answer.to_string(),
        },
        Generated {
            path: "contracts/board.json",
            text: alone.to_string(),
        },
    ]);

    assert_eq!(
        found,
        [
            "[OUT-004] contracts/board-answer.json:1: `Held`'s spec field `columns` does not say where its default comes from. — fix: Give the field `x-default-from`, one of the sources that `Source` lists.",
            "[OUT-004] contracts/board.json:1: `Alone`'s spec field `columns` does not say where its default comes from. — fix: Give the field `x-default-from`, one of the sources that `Source` lists.",
        ]
    );
}
