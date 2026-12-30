// SPDX-License-Identifier: Apache-2.0
//! The table of the endpoints: each row's name, address and permission, and the commands that it holds.

mod api;

use std::collections::{BTreeMap, BTreeSet};

use firstorder_wire::board::Command;
use firstorder_wire::endpoints::{Asks, Endpoint, Method, Query, Shape, Takes, declared};
use serde_json::{Value, json};

/// Each endpoint by its name, its method, its path below its collection's, which is `/v1/orgs/{org}/` and the first part of its name, and the permission that it holds, or none.
const ROWS: [(&str, &str, &str, Option<&str>); 38] = [
    ("cards.create", "POST", "", Some("card.create")),
    ("cards.edit", "POST", "/{card}/edit", Some("card.edit")),
    ("cards.move", "POST", "/{card}/move", Some("card.move")),
    (
        "cards.accept",
        "POST",
        "/{card}/accept",
        Some("card.accept"),
    ),
    (
        "cards.decline",
        "POST",
        "/{card}/decline",
        Some("card.decline"),
    ),
    ("cards.close", "POST", "/{card}/close", Some("card.close")),
    (
        "cards.reopen",
        "POST",
        "/{card}/reopen",
        Some("card.reopen"),
    ),
    ("cards.split", "POST", "/{card}/split", Some("card.split")),
    ("cards.take", "POST", "/{card}/take", Some("card.take")),
    (
        "cards.hand-back",
        "POST",
        "/{card}/hand-back",
        Some("card.take"),
    ),
    (
        "cards.assign",
        "POST",
        "/{card}/assign",
        Some("card.assign"),
    ),
    (
        "cards.set-owner",
        "POST",
        "/{card}/set-owner",
        Some("card.assign"),
    ),
    (
        "cards.comment",
        "POST",
        "/{card}/comment",
        Some("card.comment"),
    ),
    (
        "cards.edit-comment",
        "POST",
        "/{card}/edit-comment",
        Some("card.comment"),
    ),
    (
        "cards.withdraw-comment",
        "POST",
        "/{card}/withdraw-comment",
        Some("card.comment"),
    ),
    ("cards.note", "POST", "/{card}/note", Some("card.note")),
    ("cards.tag", "POST", "/{card}/tag", Some("card.tag")),
    ("cards.untag", "POST", "/{card}/untag", Some("card.tag")),
    ("cards.link", "POST", "/{card}/link", Some("card.link")),
    ("cards.unlink", "POST", "/{card}/unlink", Some("card.link")),
    (
        "cards.attach",
        "POST",
        "/{card}/attach",
        Some("card.attach"),
    ),
    ("cards.ask", "POST", "/{card}/ask", Some("card.ask")),
    (
        "cards.answer",
        "POST",
        "/{card}/answer",
        Some("card.answer"),
    ),
    (
        "cards.withdraw-ask",
        "POST",
        "/{card}/withdraw-ask",
        Some("card.ask"),
    ),
    ("cards.confirm-shown", "POST", "/{card}/confirm-shown", None),
    ("cards.check", "POST", "/{card}/check", Some("card.check")),
    ("cards.waive", "POST", "/{card}/waive", Some("card.waive")),
    ("cards.read", "GET", "/{card}", Some("card.read")),
    ("feed.read", "GET", "", Some("board.read")),
    ("settings.read", "GET", "", Some("settings.read")),
    ("tags.list", "GET", "", Some("policy.read")),
    ("tags.read", "GET", "/{tag}", Some("policy.read")),
    ("policy.read", "GET", "", Some("policy.read")),
    ("pools.make", "PUT", "/{pool}", Some("pool.manage")),
    (
        "pools.runner-register",
        "POST",
        "/{pool}/runner/register",
        None,
    ),
    ("pools.runner-claim", "POST", "/{pool}/runner/claim", None),
    ("pools.runner-return", "POST", "/{pool}/runner/return", None),
    ("pools.runner-retire", "POST", "/{pool}/runner/retire", None),
];

/// The table declares each endpoint with its address and the permission that a caller needs to call it, the first of them where it asks several.
///
/// Scenario: each row of the table is read beside the list of this file.
///
/// Expected behavior:
/// - the rows are the 38 of the list, in its order, each with its name, its method, its path and its permission.
#[test]
fn each_endpoint_is_declared_with_its_address_and_its_permission() {
    let rows: Vec<_> = declared()
        .map(|endpoint| {
            let method = match endpoint.address.method {
                Method::Get => "GET",
                Method::Post => "POST",
                Method::Put => "PUT",
            };
            let asks = match endpoint.asks {
                Asks::Permission(permission) => Some(json!(permission)),
                Asks::Connector | Asks::Pool => None,
            };
            (endpoint.name(), method, endpoint.path(), asks)
        })
        .collect();
    let listed = ROWS.map(|(name, method, path, permission)| {
        let (collection, _) = name.split_once('.').unwrap();
        (
            name.to_owned(),
            method,
            format!("/v1/orgs/{{org}}/{collection}{path}"),
            permission.map(|permission| json!(permission)),
        )
    });

    assert_eq!(rows, listed);
}

/// Every endpoint asks a permission but those that one sort of caller alone calls, which are named here, so that another that asks none is seen.
///
/// Scenario: the endpoints of the table that ask no permission are listed, each with the one sort of caller that it says calls it.
///
/// Expected behavior:
/// - a connector alone calls `cards.confirm-shown`, and nothing else;
/// - a pool's runner alone calls the four of a pool, and nothing else.
#[test]
fn each_endpoint_that_asks_no_permission_says_who_alone_calls_it() {
    let none: Vec<(String, &str)> = declared()
        .filter_map(|endpoint| match endpoint.asks {
            Asks::Permission(_) => None,
            Asks::Connector => Some((endpoint.name(), "connector")),
            Asks::Pool => Some((endpoint.name(), "runner")),
        })
        .collect();

    assert_eq!(
        none,
        [
            ("cards.confirm-shown", "connector"),
            ("pools.runner-register", "runner"),
            ("pools.runner-claim", "runner"),
            ("pools.runner-return", "runner"),
            ("pools.runner-retire", "runner"),
        ]
        .map(|(name, caller)| (name.to_owned(), caller))
    );
}

/// Every command has an endpoint, which takes the arguments of that command and no other's, and no two endpoints go by one name or by one method and path.
///
/// Scenario: the rows that take a command are read beside the one list of the commands, and each row's name, and its method and path, are counted.
///
/// Expected behavior:
/// - the acts of the rows that take a command are the commands' names, each once, in the commands' order;
/// - each takes the definition of its own name in the commands' contract, and each but `create`'s may be given the revision that its caller expects;
/// - each name, and each method and path, is of one row.
#[test]
fn every_command_has_an_endpoint_of_its_own() {
    let commands: Vec<_> = declared()
        .filter_map(|endpoint| match endpoint.takes {
            Takes::Nothing | Takes::Call(_) | Takes::Write(_) => None,
            Takes::Command(shape) => Some((endpoint.act, shape, endpoint.query)),
        })
        .collect();
    let names: BTreeSet<String> = declared().map(Endpoint::name).collect();
    let places: BTreeSet<String> = declared()
        .map(|endpoint| format!("{:?} {}", endpoint.address.method, endpoint.path()))
        .collect();

    assert_eq!(
        commands.iter().map(|(act, _, _)| *act).collect::<Vec<_>>(),
        Command::NAMES
    );
    for (act, shape, query) in commands {
        let own = Shape {
            contract: "commands.json",
            definition: act,
        };
        let expects: &[Query] = if act == "create" {
            &[]
        } else {
            &[Query::Expect]
        };
        assert_eq!((shape, query), (own, expects), "{act}");
    }
    assert_eq!(names.len(), declared().count());
    assert_eq!(places.len(), declared().count());
}

/// What an endpoint that takes a command says of itself begins with what the command says of itself, so that the two sentences, each written by hand, say one thing.
///
/// Scenario: the sentence of each command, which the schema of `Command` gives as the description of its case, is read beside what the row that takes the command says.
///
/// Expected behavior:
/// - the schema gives a sentence to each command, and to nothing else;
/// - what each of those rows says begins with the sentence of its command.
#[test]
fn an_endpoint_says_first_what_its_command_says() {
    let schema: Value = schemars::schema_for!(Command).into();
    let sentences: BTreeMap<&str, &str> = schema["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            (
                case["properties"]["command"]["const"].as_str().unwrap(),
                case["description"].as_str().unwrap(),
            )
        })
        .collect();

    assert_eq!(
        sentences.keys().copied().collect::<BTreeSet<_>>(),
        Command::NAMES.iter().copied().collect()
    );
    for endpoint in declared() {
        match endpoint.takes {
            Takes::Nothing | Takes::Call(_) | Takes::Write(_) => {}
            Takes::Command(_) => {
                let (act, says) = (endpoint.act, endpoint.says);
                let sentence = sentences[act];
                assert!(
                    says.starts_with(sentence),
                    "`{act}`: the row says `{says}`, and the command `{sentence}`"
                );
            }
        }
    }
}
