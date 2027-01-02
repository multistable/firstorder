// SPDX-License-Identifier: Apache-2.0
//! The calls of the TypeScript client against the built program: `node` runs `typescript/firstorder/tests/call.ts`, which makes each by the client's own function, and what the program answers it is held beside its answer to the same request written byte by byte. What the client does where no envelope answers is held by its own tests, over a listener that answers what the program would not.

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::slice;

use serde_json::{Value, json};
use wire::endpoints::{Answers, Asks, Endpoint, REFUSED, Takes, declared};
use wire::{Sample as _, board};

use super::runners::{self, defined};
use crate::calls::attempts::{FAR, signed};
use crate::calls::table::{asked, making};
use crate::calls::{CARD, OTHER, Served, by, http, made_up, pairs, served};
use crate::policy::{folder, with_repositories};
use crate::running::{Running, line};
use crate::serve::{LOCAL, fresh, local};

/// The client's code that no type of this crate knows, named so that a change to it owes these tests.
const _: [&str; 19] = [
    include_str!("../../../../../../typescript/firstorder/src/api/asks.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/boards.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/caller.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/cards-commands-2.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/cards-commands.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/cards.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/feed.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/policy.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/pools.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/repositories.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/settings.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/state.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/tags.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/tokens.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/turns-commands-2.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/turns-commands.ts"),
    include_str!("../../../../../../typescript/firstorder/src/api/turns.ts"),
    include_str!("../../../../../../typescript/firstorder/src/send.ts"),
    include_str!("../../../../../../typescript/firstorder/tests/call.ts"),
];

/// Makes `calls` of the program at `server` by `token` through the client, in order, in one run of `node`, and returns the answer to each. Neither the address nor the token is among the words that the run is started with.
fn made(server: &Served, token: &str, calls: &[Value]) -> Vec<Value> {
    let package = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../typescript/firstorder");
    let mut node = Command::new("node");
    node.arg("tests/call.ts")
        .current_dir(package)
        .env("FIRSTORDER_URL", format!("http://{}", server.listen))
        .env("FIRSTORDER_TOKEN", token)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut running = Running::spawn(&mut node);
    write!(running.input(), "{}", json!(calls)).unwrap();
    let output = running.output();
    let answers = line(&output).unwrap_or_else(|| panic!("one line of answers: {output:?}"));
    answers.as_array().unwrap().clone()
}

/// Returns the call of a pool's runner (of a pool), or of a turn host, that `endpoint` takes, as its answer names it: `claim` of `runner-claim`, and `report` of `report`.
fn call_of(endpoint: &Endpoint) -> &'static str {
    let act = endpoint.act;
    act.strip_prefix("runner-").unwrap_or(act)
}

/// Returns the word by which `endpoint` names itself in what it answers; none for a read, whose answer may be lines, which name nothing.
fn word_of(endpoint: &Endpoint) -> Option<&'static str> {
    match endpoint.takes {
        Takes::Nothing | Takes::Delivery => None,
        Takes::Command(_) | Takes::Make(_) => Some(endpoint.act),
        Takes::Call(_) => Some(call_of(endpoint)),
    }
}

/// Returns what the details of the refusal of `endpoint`'s request quote of it: of the making of a pool, the pool of its path and a slot of its body; of any other, nothing that this test asks for.
fn quoted_by(endpoint: &Endpoint) -> &'static [&'static str] {
    match endpoint.takes {
        Takes::Make(_) => &["`main`", "three"],
        Takes::Nothing | Takes::Command(_) | Takes::Call(_) | Takes::Delivery => &[],
    }
}

/// Returns each request that the table's endpoints take, but the one that takes no token, which the client has no call for, as its endpoint, the key that it is sent under, empty where it takes none, and its body: of a command, one for each sample of its arguments, of a read, one without a body, of the making of a pool, one whose refusal quotes the id of its address and what its body holds, and of a pool's runner (of a pool), or of a turn host, its one call.
fn requests() -> Vec<(&'static Endpoint, String, Option<Value>)> {
    let commands: Vec<Value> = board::Command::samples()
        .iter()
        .map(|command| serde_json::to_value(command).unwrap())
        .collect();
    let mut all = Vec::new();
    for endpoint in declared() {
        match endpoint.takes {
            Takes::Delivery => {}
            Takes::Nothing => all.push((endpoint, String::new(), None)),
            Takes::Command(_) => {
                let own = commands
                    .iter()
                    .filter(|command| command["command"] == endpoint.act);
                for (number, command) in own.enumerate() {
                    let key = format!("{}-{number}", endpoint.act);
                    all.push((endpoint, key, Some(command["args"].clone())));
                }
            }
            Takes::Make(_) => {
                let slots = json!({ "build": "three", "investigate": 0 });
                let body = json!({ "id": "other", "spec": { "slots": slots } });
                all.push((endpoint, String::new(), Some(body)));
            }
            Takes::Call(_) => {
                let body = serde_json::from_str(&asked(endpoint).unwrap().body).unwrap();
                all.push((endpoint, String::new(), Some(body)));
            }
        }
    }
    all
}

/// Returns the path of `endpoint` at the organisation, the card, the pool, the board, the tag, the repository, the token and the turn that the client's calls name.
fn path_of(endpoint: &Endpoint) -> String {
    endpoint
        .path()
        .replace("{org}", LOCAL)
        .replace("{card}", OTHER)
        .replace("{pool}", "main")
        .replace("{board}", "fo")
        .replace("{tag}", "paused")
        .replace("{repository}", "core")
        .replace("{token}", OTHER)
        .replace("{turn}", "1")
}

/// The client has a call for each endpoint of the table that takes a token, which reaches that endpoint and no other, and brings back what it answers.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, with a pool `main` and a token of its own; for each endpoint that the table declares, and each sample of its command's arguments, the client's call is made under a key of its own, at a card that is not there, or of the board `fo`, or of the tag `paused`, or of the repository `core`, or of a token that is not there, or as the runner of the pool, by the pool's token, or of the turn 1 of that card, by a token of its attempt 1 that the test writes; then the same request of each is written byte by byte, in the same order.
///
/// Expected behavior:
/// - every endpoint of the table is called but `deliveries.receive`, which a forge alone calls, by its signature;
/// - each answer, or each line of one that is lines, is one that the definitions of its row admit, a command's names the command, a pool's making itself and a runner's or a turn host's the call, and none says that the request could not be read or that its caller is unknown, so each was judged by what it holds;
/// - the making's is `invalid`, and quotes the pool of its path and the slots of its body;
/// - each is the answer that the same request has when it is written byte by byte, so the client left out none of its path, its key, the header by which it says that it makes an object, and its body.
#[tokio::test]
async fn the_typescript_client_calls_each_endpoint_of_the_table() {
    let test = fresh().await;
    let policy = with_repositories("typescript each");
    let server = served(&test, &policy, "typescript each", &[]);
    let bound = local(&test);
    runners::pool(&bound, "main").await;
    let pools = runners::token(&bound, LOCAL, "main", 1).await;
    let attempts = signed(LOCAL, OTHER, FAR);
    let shown = |endpoint: &Endpoint| match endpoint.asks {
        Asks::Permissions { first: _, also: _ }
        | Asks::OwnOr(_)
        | Asks::Connector
        | Asks::Themselves => server.token.as_str(),
        Asks::Pool => pools.as_str(),
        Asks::Attempt => attempts.as_str(),
        Asks::Signature => panic!("`{}` takes no token", endpoint.name()),
    };
    let requests = requests();

    let answers: Vec<Value> = requests
        .chunk_by(|(one, ..), (next, ..)| shown(one) == shown(next))
        .flat_map(|same| {
            let calls: Vec<Value> = same
                .iter()
                .map(|(endpoint, key, body)| {
                    json!({
                        "collection": endpoint.collection,
                        "act": endpoint.act,
                        "at": { "org": LOCAL, "card": OTHER, "turnsCard": OTHER, "pool": "main", "board": "fo", "tag": "paused", "repository": "core", "token": OTHER, "turn": "1", "key": key, "ifNoneMatch": "*" },
                        "body": body,
                    })
                })
                .collect();
            made(&server, shown(same[0].0), &calls)
        })
        .collect();
    let written: Vec<Value> = requests
        .iter()
        .map(|(endpoint, key, body)| {
            let address = endpoint.address.to_string();
            let (method, _) = address.split_once(' ').unwrap();
            let key = Some(key.as_str()).filter(|key| !key.is_empty());
            let body = body.as_ref().map_or_else(String::new, Value::to_string);
            let mut signed = by(shown(endpoint), key);
            signed.extend(making(endpoint.takes));
            let path = path_of(endpoint);
            http(server.listen, method, &path, &pairs(&signed), &body).1
        })
        .collect();
    drop(server);
    test.remove().await.unwrap();

    let uncalled: Vec<String> = declared()
        .filter(|row| requests.iter().all(|(endpoint, ..)| endpoint != row))
        .map(Endpoint::name)
        .collect();
    assert_eq!(uncalled, ["deliveries.receive"]);
    assert_eq!(answers.len(), requests.len());
    let contracts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../contracts");
    for (((endpoint, ..), answer), written) in requests.iter().zip(&answers).zip(&written) {
        if let Some(word) = word_of(endpoint) {
            assert_eq!(answer["command"], word, "{answer}");
        }
        let said = answer["error"]["details"].to_string();
        for sent in quoted_by(endpoint) {
            assert!(said.contains(sent), "{answer}");
        }
        let (shape, each) = match endpoint.answers {
            Answers::Envelope(shape) => (shape, slice::from_ref(answer)),
            Answers::Lines(shape) => (shape, answer.as_array().unwrap().as_slice()),
        };
        let contract = fs::read_to_string(contracts.join(shape.contract)).unwrap();
        let admitted = |one: &Value| {
            [shape.definition, REFUSED]
                .iter()
                .any(|name| defined(&contract, name, one))
        };
        assert!(each.iter().all(admitted), "{answer}");
        assert_ne!(answer["error"]["code"], "bad_request", "{answer}");
        assert_ne!(answer["error"]["code"], "not_signed_in", "{answer}");
        assert_eq!(answer, written);
    }
}

/// A call of the client writes once under its key, is judged by the revision that it gives, sends what its query holds, and brings back a refusal as an answer.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; in one run, the client creates the cards 1 and 2, which write the log's lines 3 and 4, edits the card 1 at its revision 1 under the key `edit-1`, sends that edit again, edits it at its revision 1 under another key, reads it, and reads the feed after the line 3, of the card 1; then it reads the card by a token that the program does not keep.
///
/// Expected behavior:
/// - the cards are created, and the edit answered alike both times;
/// - the edit at a revision that has passed is refused `stale`;
/// - the card read is at its revision 2, with the title of the first edit;
/// - the page of the feed holds the edit's line alone, the log's fifth, and its end, which names whoever sent the edit: neither the card's own first line nor the other card's;
/// - the call of the unknown token is refused `not_signed_in`.
#[tokio::test]
async fn a_call_of_the_typescript_client_writes_once_and_brings_back_a_refusal() {
    let test = fresh().await;
    let policy = folder("typescript once", "OPS", "grace@example.com");
    let server = served(&test, &policy, "typescript once", &[]);
    let token = server.token.clone();
    let edit = |key: &str, title: &str| {
        json!({
            "collection": "cards",
            "act": "edit",
            "at": { "org": LOCAL, "card": CARD, "key": key, "expect": 1 },
            "body": { "title": title },
        })
    };
    let read =
        json!({ "collection": "cards", "act": "read", "at": { "org": LOCAL, "card": CARD } });
    let create = |key: &str, card: &str| {
        json!({
            "collection": "cards",
            "act": "create",
            "at": { "org": LOCAL, "key": key },
            "body": { "id": card, "title": "Export the log", "board": "fo", "tags": [] },
        })
    };
    let calls = [
        create("create-1", CARD),
        create("create-2", OTHER),
        edit("edit-1", "Export the whole log"),
        edit("edit-1", "Export the whole log"),
        edit("edit-2", "Export no log"),
        read.clone(),
        json!({
            "collection": "feed",
            "act": "read",
            "at": { "org": LOCAL, "after": 3, "ofCard": CARD },
        }),
    ];

    let answers = made(&server, &token, &calls);
    let unsigned = made(&server, &made_up(LOCAL), &[read]);
    drop(server);
    test.remove().await.unwrap();

    let [created, other, first, again, stale, card, page] = answers.as_slice() else {
        panic!("an answer for each call: {answers:?}");
    };
    assert_eq!(created["result"]["seqs"], json!([3]), "{created}");
    assert_eq!(other["result"]["seqs"], json!([4]), "{other}");
    assert_eq!(first["ok"], true, "{first}");
    assert_eq!(first, again);
    assert_eq!(stale["error"]["code"], "stale", "{stale}");
    let view = &card["result"];
    assert_eq!(
        (&view["revision"], &view["title"]),
        (&json!(2), &json!("Export the whole log")),
        "{card}"
    );
    assert_eq!(
        (&page[0]["item"]["seq"], &page[1]),
        (
            &json!(5),
            &json!({ "end": {
                "why": "closed",
                "after": 5,
                "people": [{ "actor": page[0]["item"]["actor"], "name": "Grace" }],
            } })
        ),
        "{page}"
    );
    assert_eq!(unsigned[0]["error"]["code"], "not_signed_in");
}
