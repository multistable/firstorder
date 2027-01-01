// SPDX-License-Identifier: Apache-2.0
//! The table of the endpoints: each row's name, address and permission, the credentials that open it, what the one that asks several permissions is published to ask, and the commands that it holds.

mod api;
mod asked;
mod boards;
mod caller;
mod deliveries;
mod listed;
mod repositories;
mod turns;
mod why;

use std::collections::{BTreeMap, BTreeSet};

use firstorder_wire::board::Command;
use firstorder_wire::endpoints::{
    Asks, Credential, Endpoint, Method, POLICY_ASKS, Query, Shape, Takes, declared,
};
use serde_json::{Value, json};

use crate::contracts::{API, schema};

/// Each endpoint but those of a turn's commands and the forge's, by its name, its method, its path below its collection's, which is `/v1/orgs/{org}/` and the first part of its name, but for `caller.read`, whose path names no organisation; and the permission that it holds, or none.
const ROWS: [(&str, &str, &str, Option<&str>); 53] = [
    ("caller.read", "GET", "", None),
    ("cards.list", "GET", "", Some("card.read")),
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
    ("cards.pause", "POST", "/{card}/pause", Some("card.pause")),
    ("cards.resume", "POST", "/{card}/resume", Some("card.pause")),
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
    ("cards.proof", "POST", "/{card}/proof", Some("card.proof")),
    ("cards.consult", "POST", "/{card}/consult", Some("card.ask")),
    ("cards.read", "GET", "/{card}", Some("card.read")),
    ("cards.why", "GET", "/{card}/why", Some("card.read")),
    ("asks.list", "GET", "", Some("card.read")),
    ("feed.read", "GET", "", Some("board.read")),
    ("settings.read", "GET", "", Some("settings.read")),
    ("boards.list", "GET", "", Some("board.read")),
    ("boards.read", "GET", "/{board}", Some("board.read")),
    ("tags.list", "GET", "", Some("policy.read")),
    ("tags.read", "GET", "/{tag}", Some("policy.read")),
    ("repositories.list", "GET", "", Some("repository.read")),
    (
        "repositories.read",
        "GET",
        "/{repository}",
        Some("repository.read"),
    ),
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
    ("turns.card", "GET", "/{card}/{turn}/card", None),
    ("turns.report", "POST", "/{card}/{turn}/report", None),
    ("turns.end", "POST", "/{card}/{turn}/end", None),
];

/// The table declares each endpoint with its address and the permission that a caller needs to call it, the first of them where it asks several.
///
/// Scenario: each row of the table is read beside the list of this file, and the one endpoint that is no organisation's after it.
///
/// Expected behavior:
/// - the rows are those of the list, in its order, each with its name, its method, its path and its permission;
/// - after them comes `deliveries.receive`, whose path names no organisation, and which holds no permission;
/// - and then one for each command that the board has, in the commands' order, by which a turn sends it, and which holds no permission.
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
                Asks::Connector
                | Asks::Pool
                | Asks::Attempt
                | Asks::Themselves
                | Asks::Signature => None,
            };
            (endpoint.name(), method, endpoint.path(), asks)
        })
        .collect();
    let listed = ROWS.map(|(name, method, path, permission)| {
        let (collection, _) = name.split_once('.').unwrap();
        let below = if collection == "caller" {
            "/v1"
        } else {
            "/v1/orgs/{org}"
        };
        (
            name.to_owned(),
            method,
            format!("{below}/{collection}{path}"),
            permission.map(|permission| json!(permission)),
        )
    });
    let mut listed = listed.to_vec();
    listed.push((
        "deliveries.receive".to_owned(),
        "POST",
        "/v1/deliveries/{app}".to_owned(),
        None,
    ));
    let of_a_turn = Command::NAMES.iter().map(|name| {
        let path = format!("/v1/orgs/{{org}}/turns/{{card}}/{{turn}}/commands/{name}");
        (format!("turns.{name}"), "POST", path, None)
    });

    assert_eq!(
        rows,
        listed.into_iter().chain(of_a_turn).collect::<Vec<_>>()
    );
}

/// Every endpoint's path names the organisation that it answers for but the one that tells a caller who they are and the one that takes in the forge's deliveries, and each row says of itself which it is, so that no other joins these two unread.
///
/// Scenario: what each row of the table says of its path is read beside the path.
///
/// Expected behavior:
/// - a row says that its path names its organisation where that path opens with `/v1/orgs/{org}/`, and nowhere else;
/// - `caller.read` and `deliveries.receive` alone say that they name none.
#[test]
fn every_path_but_two_names_its_organisation() {
    for endpoint in declared() {
        let opens = endpoint.address.path.starts_with("/v1/orgs/{org}/");
        assert_eq!(endpoint.names_its_organisation(), opens, "{endpoint:?}");
    }
    let none = declared().filter(|endpoint| !endpoint.names_its_organisation());
    let none: Vec<String> = none.map(Endpoint::name).collect();

    assert_eq!(none, ["caller.read", "deliveries.receive"]);
}

/// Every endpoint asks a permission but those that one sort of caller alone calls, and the one by which each caller asks of themselves, which are named here, so that another that asks none is seen.
///
/// Scenario: the endpoints of the table that ask no permission are listed, each with the one sort of caller that it says calls it.
///
/// Expected behavior:
/// - whoever calls `caller.read` asks of themselves, and of nothing else so;
/// - a connector alone calls `cards.confirm-shown`, and nothing else;
/// - a pool's runner alone calls the four of a pool, and nothing else;
/// - a turn host alone calls `turns.card`, `turns.report` and `turns.end`, and each of its turn's commands, and nothing else;
/// - a forge alone calls `deliveries.receive`, by what it signs and with no token, and nothing else.
#[test]
fn each_endpoint_that_asks_no_permission_says_who_alone_calls_it() {
    let none: Vec<(String, &str)> = declared()
        .filter_map(|endpoint| match endpoint.asks {
            Asks::Permission(_) => None,
            Asks::Connector => Some((endpoint.name(), "connector")),
            Asks::Pool => Some((endpoint.name(), "runner")),
            Asks::Attempt => Some((endpoint.name(), "turn host")),
            Asks::Themselves => Some((endpoint.name(), "themselves")),
            Asks::Signature => Some((endpoint.name(), "forge")),
        })
        .collect();

    let alone = [
        ("caller.read", "themselves"),
        ("cards.confirm-shown", "connector"),
        ("pools.runner-register", "runner"),
        ("pools.runner-claim", "runner"),
        ("pools.runner-return", "runner"),
        ("pools.runner-retire", "runner"),
        ("turns.card", "turn host"),
        ("turns.report", "turn host"),
        ("turns.end", "turn host"),
        ("deliveries.receive", "forge"),
    ]
    .map(|(name, caller)| (name.to_owned(), caller));
    let sent = Command::NAMES
        .iter()
        .map(|name| (format!("turns.{name}"), "turn host"));

    assert_eq!(none, alone.into_iter().chain(sent).collect::<Vec<_>>());
}

/// Each endpoint says which credentials open it, and a browser's sign-in opens each that a laptop's token does and no other, so that no page reaches what a pool's runner or a turn host alone calls.
///
/// Scenario: each endpoint of the table is read by its name, with the credentials that it says open it.
///
/// Expected behavior:
/// - a laptop's token and a sign-in open the making of a pool, and no automation's does;
/// - a pool's token alone opens the four calls of its runner, and an attempt's alone those of a turn host, each of its turn's commands among them;
/// - none opens the endpoint of the forge's deliveries, which a signature does;
/// - a laptop's, an automation's and a sign-in open each other.
#[test]
fn each_endpoint_says_which_credentials_open_it() {
    for endpoint in declared() {
        let name = endpoint.name();
        let opened: &[Credential] = match name.as_str() {
            "pools.make" => &[Credential::Laptop, Credential::SignIn],
            "pools.runner-register"
            | "pools.runner-claim"
            | "pools.runner-return"
            | "pools.runner-retire" => &[Credential::Pool],
            _ if endpoint.collection == "turns" => &[Credential::Attempt],
            "deliveries.receive" => &[],
            _ => &[
                Credential::Laptop,
                Credential::Automation,
                Credential::SignIn,
            ],
        };

        assert_eq!(endpoint.opened_by, opened, "{name}");
    }
}

/// The read of the whole policy is published as one that asks more than the permission that is listed of it: its description names each, and the document says so of it alone.
///
/// Scenario: the endpoint `GET /v1/orgs/{org}/policy` of the committed contract is read, with the document's own description and that of the scheme of a caller's token, beside the permissions that the program asks there.
///
/// Expected behavior:
/// - it names its organisation and nothing else, lists `policy.read`, takes no body, and answers what the policy's contract states;
/// - its description names `policy.read`, `member.read`, `repository.read` and `settings.read`, in this order, and no other, and the program asks these, in this order;
/// - the document says that one endpoint asks more than the one that is listed of it, the read of the whole policy; and the scheme, that the list names the first alone of what that read asks.
#[test]
fn the_read_of_the_whole_policy_names_each_permission_that_it_asks() {
    let api = schema(API);
    let policy = &api["paths"]["/v1/orgs/{org}/policy"]["get"];
    let said = policy["description"].as_str().unwrap();
    let named: Vec<&str> = said.split('`').skip(1).step_by(2).collect();
    let document = api["info"]["description"].as_str().unwrap();
    let scheme = &api["components"]["securitySchemes"]["token"]["description"];
    let scheme = scheme.as_str().unwrap();

    assert_eq!(
        policy["parameters"],
        json!([{"$ref": "#/components/parameters/org"}])
    );
    assert_eq!(policy["security"], json!([{"token": ["policy.read"]}]));
    assert_eq!(policy.get("requestBody"), None);
    assert_eq!(
        policy["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "policy.json#/$defs/Answered"
    );
    assert_eq!(
        named,
        [
            "policy.read",
            "member.read",
            "repository.read",
            "settings.read"
        ]
    );
    assert_eq!(json!(POLICY_ASKS), json!(named));
    assert!(
        document.contains(
            "One asks more than the one that is listed of it, whatever its caller sends: the read of the whole policy,"
        ),
        "{document}"
    );
    assert!(
        scheme.contains(
            "names the one permission that the endpoint asks, as `permissions.json` publishes it, or, of the read of the whole policy, the first of those that its description names."
        ),
        "{scheme}"
    );
}

/// Every command has an endpoint to a card and one of a turn's, each of which takes the arguments of that command and no other's, and no two endpoints go by one name or by one method and path.
///
/// Scenario: the rows that take a command are read beside the one list of the commands, and each row's name, and its method and path, are counted.
///
/// Expected behavior:
/// - the acts of the cards' rows that take a command are the commands' names, each once, in the commands' order, and so are those of the turns', and no other collection takes one;
/// - each takes the definition of its own name in the commands' contract, and each but `create`'s may be given the revision that its caller expects;
/// - each name, and each method and path, is of one row.
#[test]
fn every_command_has_an_endpoint_of_its_own() {
    let commands: Vec<_> = declared()
        .filter_map(|endpoint| match endpoint.takes {
            Takes::Nothing | Takes::Call(_) | Takes::Make(_) | Takes::Delivery => None,
            Takes::Command(shape) => {
                Some((endpoint.collection, endpoint.act, shape, endpoint.query))
            }
        })
        .collect();
    let names: BTreeSet<String> = declared().map(Endpoint::name).collect();
    let places: BTreeSet<String> = declared()
        .map(|endpoint| format!("{:?} {}", endpoint.address.method, endpoint.path()))
        .collect();

    assert_eq!(
        commands
            .iter()
            .map(|(collection, act, _, _)| (*collection, *act))
            .collect::<Vec<_>>(),
        ["cards", "turns"]
            .into_iter()
            .flat_map(|collection| Command::NAMES.iter().map(move |act| (collection, *act)))
            .collect::<Vec<_>>()
    );
    for (_, act, shape, query) in commands {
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
            Takes::Nothing | Takes::Call(_) | Takes::Make(_) | Takes::Delivery => {}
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
