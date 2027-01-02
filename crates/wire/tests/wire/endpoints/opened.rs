// SPDX-License-Identifier: Apache-2.0
//! What opens an endpoint and by what word it answers: what the rows say of each other, and the schemes of the contract of the API.

use std::collections::BTreeMap;

use firstorder_wire::endpoints::{Address, Endpoint, Method, declared};
use serde_json::{Value, json};

use crate::contracts::{API, schema};

/// Rows that share an address are opened by the same credentials, so that whoever mounts the address may read them of any one of its rows; and an address that no endpoint has gives no row.
///
/// Scenario: the rows of the table are gathered by their address, and the row of each address is asked for; and so is that of a path that no endpoint holds, and that of the cards' by a method that none has there.
///
/// Expected behavior:
/// - the commands to a card share one address, and so do a turn's, and no other rows do;
/// - each row of an address is opened by what its first row is;
/// - the two addresses that no endpoint has give none.
#[test]
fn rows_of_one_address_are_opened_by_the_same_credentials() {
    let mut shared: BTreeMap<String, Vec<&Endpoint>> = BTreeMap::new();
    for endpoint in declared() {
        let rows = shared.entry(endpoint.address.to_string()).or_default();
        rows.push(endpoint);
        let first = endpoint.address.row().unwrap();
        assert_eq!(endpoint.opened_by, first.opened_by, "{endpoint:?}");
        assert_eq!(rows[0], first, "{endpoint:?}");
    }
    shared.retain(|_, rows| rows.len() > 1);

    assert_eq!(
        shared.keys().collect::<Vec<_>>(),
        [
            "POST /v1/orgs/{org}/cards/{card}/{command}",
            "POST /v1/orgs/{org}/turns/{card}/{turn}/commands/{command}",
        ]
    );
    for (method, path) in [
        (Method::Get, "/v1/orgs/{org}/things"),
        (Method::Put, "/v1/orgs/{org}/cards"),
    ] {
        assert_eq!(Address { method, path }.row(), None, "{path}");
    }
}

/// An endpoint answers by its act but where that says no more than that it reads or lists, or what a pool's runner does: each of those answers by the word of its own row.
///
/// Scenario: the rows of the table whose word is not their act are listed.
///
/// Expected behavior:
/// - they are those that this test writes out, each with its word.
#[test]
fn an_endpoint_answers_by_its_act_but_for_those_named_here() {
    let others: Vec<_> = declared()
        .filter(|endpoint| endpoint.answers_as != endpoint.act)
        .map(|endpoint| (endpoint.name(), endpoint.answers_as))
        .collect();

    assert_eq!(
        others,
        [
            ("caller.read", "caller"),
            ("cards.list", "cards"),
            ("cards.read", "card"),
            ("asks.list", "asks"),
            ("feed.read", "feed"),
            ("settings.read", "settings"),
            ("boards.list", "boards"),
            ("boards.read", "board"),
            ("tags.list", "tags"),
            ("tags.read", "tag"),
            ("repositories.list", "repositories"),
            ("repositories.read", "repository"),
            ("policy.read", "policy"),
            ("state.read", "state"),
            ("tokens.list", "tokens"),
            ("pools.runner-register", "register"),
            ("pools.runner-claim", "claim"),
            ("pools.runner-return", "return"),
            ("pools.runner-retire", "retire"),
        ]
        .map(|(name, word)| (name.to_owned(), word))
    );
}

/// Each credential that an endpoint takes has a scheme of its own, which says how a request shows it, whose it is and what it may not do, so that no sentence of an endpoint has to.
///
/// Scenario: the schemes of the committed contract are read, and then that of a browser's sign-in alone.
///
/// Expected behavior:
/// - they are a laptop's, an automation's, a browser's sign-in, a pool's and an attempt's, and no other; each but the sign-in is a bearer's token;
/// - a laptop's holds no personal permission, and a pool's and an attempt's hold none;
/// - the sign-in is a cookie, by its name under `serve`; its description says that the program's own pages send it, that no script reads it, and that a request that shows it is refused unless the browser says that it comes from one of those pages, and names it both as it is under `serve` and as it is under `up`.
#[test]
fn each_credential_has_a_scheme_of_its_own() {
    let api = schema(API);
    let schemes = api["components"]["securitySchemes"].as_object().unwrap();
    let says = |scheme: &str| schemes[scheme]["description"].as_str().unwrap();
    let bearers = ["laptop", "automation", "pool", "attempt"];

    assert_eq!(
        schemes.keys().collect::<Vec<_>>(),
        ["laptop", "automation", "sign-in", "pool", "attempt"]
    );
    for scheme in bearers.map(|name| &schemes[name]) {
        assert_eq!(
            [&scheme["type"], &scheme["scheme"]],
            ["http", "bearer"],
            "{scheme}"
        );
    }
    assert!(
        says("laptop").contains("no permission that `permissions.json` says is `personal`"),
        "{}",
        says("laptop")
    );
    for none in ["pool", "attempt"] {
        assert!(
            says(none).contains("It holds no permission"),
            "{}",
            says(none)
        );
    }
    let without_words: Value = schemes["sign-in"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(field, _)| *field != "description")
        .map(|(field, value)| (field.clone(), value.clone()))
        .collect();
    assert_eq!(
        without_words,
        json!({"type": "apiKey", "in": "cookie", "name": "__Host-firstorder"})
    );
    for said in [
        "It is a cookie that the program's own pages send: no script reads it, and a request that shows it is refused unless the browser says that it comes from one of those pages.",
        "Under `serve` its name is `__Host-firstorder`; and under `up`, which its own machine alone reaches, `firstorder-` and the number of the port at which `up` listens.",
    ] {
        assert!(says("sign-in").contains(said), "{}", says("sign-in"));
    }
}
