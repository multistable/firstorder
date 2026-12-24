// SPDX-License-Identifier: Apache-2.0
//! The built program's card commands against a served program, by the first token that it wrote: what a command expects of its card, and a command sent again under its key; the query of a command's endpoint; and what the served program's HTTP itself answers.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use wire::endpoints::{COMMAND, CREATE, EXPECT};

use crate::calls::{CARD, First, Served, by, http, pairs, read, served};
use crate::line;
use crate::policy::folder;
use crate::running::{Running, WAIT};
use crate::serve::fresh;

/// The fix of `stale`, as every endpoint that takes a command words it.
const STALE: &str = "Read the card again and decide on it as it stands; send what is still wanted under a new key, expecting the revision that its card view now shows.";

/// Runs the built program with `words` against `server`, as its first owner's laptop: the address where it listens and the token that it wrote, in `FIRSTORDER_URL` and `FIRSTORDER_TOKEN`, with no folder of settings of the machine's. Returns the status that it exits with and the one line that it printed, and fails the test where it printed anything else or wrote to standard error. The tests that run a command of the program against a served one run it through this.
pub(crate) fn commanded(server: &Served, words: &[&str]) -> (Option<i32>, Value) {
    let token = server
        .token
        .as_deref()
        .expect("the program wrote its first token");
    let mut command = Command::new(env!("CARGO_BIN_EXE_firstorder"));
    command
        .args(words)
        .env("FIRSTORDER_URL", format!("http://{}", server.listen))
        .env("FIRSTORDER_TOKEN", token)
        .env("HOME", env!("CARGO_TARGET_TMPDIR"))
        .env_remove("XDG_CONFIG_HOME")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = Running::spawn(&mut command).output();
    let said = line(&output)
        .unwrap_or_else(|| panic!("one line, and nothing on standard error: {output:?}"));
    (output.status.code(), said)
}

/// The card commands of the built program act on a served card: a create sent again under its key writes once, and a move or a link that expects the card's revision commits, while one that expects an older revision is refused `stale`, writing nothing.
///
/// Scenario: the program serves on an empty test database and writes the first token; `card create` runs twice under the key `create-1`; `card show` reads the card by its id; `card move` moves it to `waiting_for_yes`, by its key, expecting the revision 1; `card link` links it to a pull, expecting the revision 1, then the revision 2; `card show` reads it again.
///
/// Expected behavior:
/// - both creates exit 0 with one answer, and the card stands at the revision 1;
/// - the move exits 0, at the revision 2, with `expect` 1 among its arguments;
/// - the first link is refused `stale`, exit 4, with the endpoint's fix, and `expect` 1 among its arguments;
/// - the second link exits 0, at the revision 3;
/// - the card is at the revision 3, in `waiting_for_yes`, with one link.
#[tokio::test]
async fn the_card_commands_act_on_a_served_card_as_far_as_it_expects() {
    let test = fresh().await;
    let policy = folder("commands expect", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands expect", First::Token, &[]);
    let create = [
        "card",
        "create",
        "--title",
        "Export the log",
        "--board",
        "fo",
        "--key",
        "create-1",
    ];

    let created = commanded(&server, &create);
    let again = commanded(&server, &create);
    let card = created.1["args"]["card"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let shown = commanded(&server, &["card", "show", &card]);
    let key = shown.1["result"]["key"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let moved = commanded(
        &server,
        &["card", "move", &key, "waiting_for_yes", "--expect", "1"],
    );
    let link = |expect: &str| {
        let words = [
            "card",
            "link",
            &card,
            "--kind",
            "pull",
            "--address",
            "example/widgets#12",
            "--expect",
            expect,
        ];
        commanded(&server, &words)
    };
    let stale = link("1");
    let linked = link("2");
    let last = commanded(&server, &["card", "show", &card]);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(created.0, Some(0), "{}", created.1);
    assert_eq!(created.1, again.1);
    assert_eq!(shown.1["result"]["revision"], 1, "{}", shown.1);
    assert_eq!(moved.0, Some(0), "{}", moved.1);
    assert_eq!(moved.1["result"]["revision"], 2, "{}", moved.1);
    assert_eq!(moved.1["args"]["expect"], 1, "{}", moved.1);
    assert_eq!(stale.0, Some(4), "{}", stale.1);
    assert_eq!(stale.1["error"]["code"], "stale", "{}", stale.1);
    assert_eq!(stale.1["fix"], STALE, "{}", stale.1);
    assert_eq!(stale.1["args"]["expect"], 1, "{}", stale.1);
    assert_eq!(linked.0, Some(0), "{}", linked.1);
    assert_eq!(linked.1["result"]["revision"], 3, "{}", linked.1);
    let view = &last.1["result"];
    assert_eq!(
        (&view["revision"], &view["role"]),
        (&json!(3), &json!("waiting_for_yes")),
        "{view}"
    );
    assert_eq!(view["links"].as_array().map(Vec::len), Some(1), "{view}");
}

/// A key sent again with another revision expected is answered from its receipt, as the command was the first time: one refused `stale` stays `stale` under its key, and one committed stays committed.
///
/// Scenario: the program serves on an empty test database and writes the first token; `card create` makes a card; `card move` moves it to `waiting_for_yes` under the key `move-1` expecting the revision 5, then again under `move-1` expecting the revision 1, its own; then under `move-2` expecting the revision 1, and again under `move-2` expecting the revision 7; `card show` reads the card.
///
/// Expected behavior:
/// - both moves under `move-1` are refused `stale`, exit 4, with one error;
/// - both moves under `move-2` exit 0 with one result, at the revision 2;
/// - the card is at the revision 2.
#[tokio::test]
async fn a_key_sent_again_with_another_expect_is_answered_from_its_receipt() {
    let test = fresh().await;
    let policy = folder("commands receipt", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands receipt", First::Token, &[]);
    let created = commanded(
        &server,
        &[
            "card",
            "create",
            "--title",
            "Export the log",
            "--board",
            "fo",
        ],
    );
    let card = created.1["args"]["card"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let moved = |key: &str, expect: &str| {
        let words = [
            "card",
            "move",
            &card,
            "waiting_for_yes",
            "--expect",
            expect,
            "--key",
            key,
        ];
        commanded(&server, &words)
    };

    let stale = [moved("move-1", "5"), moved("move-1", "1")];
    let committed = [moved("move-2", "1"), moved("move-2", "7")];
    let shown = commanded(&server, &["card", "show", &card]);
    drop(server);
    test.remove().await.unwrap();

    for (exit, said) in &stale {
        assert_eq!(*exit, Some(4), "{said}");
        assert_eq!(said["error"]["code"], "stale", "{said}");
    }
    assert_eq!(stale[0].1["error"], stale[1].1["error"]);
    for (exit, said) in &committed {
        assert_eq!(*exit, Some(0), "{said}");
        assert_eq!(said["result"]["revision"], 2, "{said}");
    }
    assert_eq!(committed[0].1["result"], committed[1].1["result"]);
    assert_eq!(shown.1["result"]["revision"], 2, "{}", shown.1);
}

/// A command's query holds `expect` alone, at most once, with a whole number from 1: any other query is refused `bad_request` and writes nothing, while a create's query is not read.
///
/// Scenario: the program serves on an empty test database and writes the first token; the card 1 is created with the query `expect=9`; a comment is sent to it under a key of its own with each query of [`queries`]; then with `expect=1`, and with an empty query; the card is read.
///
/// Expected behavior:
/// - the create is answered 200;
/// - each query of [`queries`] is answered 422 `bad_request`, whose sentence opens with what is wrong with the query;
/// - `expect=1` and the empty query are each answered 200, and the card is at the revision 3.
#[tokio::test]
async fn a_query_that_is_not_one_expect_is_refused_and_writes_nothing() {
    let test = fresh().await;
    let policy = folder("commands query", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands query", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let listen = server.listen;
    let create = json!({ "id": CARD, "title": "Export the log", "board": "fo", "tags": [] });
    let comment = |n: usize| {
        json!({ "comment": format!("00000000-0000-4000-8000-0000000{n:05}"), "body": "Words." })
            .to_string()
    };
    let sent = |n: usize, query: &str| {
        let path = COMMAND
            .replace("{card}", CARD)
            .replace("{command}", "comment");
        let key = format!("comment-{n}");
        http(
            listen,
            "POST",
            &format!("{path}{query}"),
            &pairs(&by(&token, Some(&key))),
            &comment(n),
        )
    };

    let created = http(
        listen,
        "POST",
        &format!("{CREATE}?{EXPECT}=9"),
        &pairs(&by(&token, Some("create-1"))),
        &create.to_string(),
    );
    let refused: Vec<_> = queries()
        .iter()
        .enumerate()
        .map(|(n, (query, _))| sent(n, query))
        .collect();
    let expected = sent(100, &format!("?{EXPECT}=1"));
    let empty = sent(101, "?");
    let (_, card) = read(listen, &token, CARD);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(created.0, 200, "{}", created.1);
    for ((status, answer), (query, opening)) in refused.iter().zip(queries()) {
        let message = answer["error"]["message"].as_str().unwrap_or_default();
        assert_eq!(
            (*status, &answer["error"]["code"]),
            (422, &json!("bad_request")),
            "{query}: {answer}"
        );
        assert!(message.starts_with(opening), "{query}: {answer}");
    }
    assert_eq!(empty.0, 200, "{}", empty.1);
    assert_eq!(expected.0, 200, "{}", expected.1);
    assert_eq!(card["result"]["revision"], 3, "{card}");
}

/// The queries that a command's endpoint refuses, each with the opening of its refusal's sentence.
fn queries() -> [(&'static str, &'static str); 8] {
    let other = "The command's query holds a name that the endpoint does not read";
    let twice = "The command's query gives `expect` more than once";
    let none = "The command's query gives `expect` a value that is no revision";
    [
        ("?expected=1", other),
        ("?expect", none),
        ("?expect=1&expect=1", twice),
        ("?expect=0", none),
        ("?expect=", none),
        ("?expect=%31", none),
        ("?expect=+1", none),
        ("?expect=4294967296", none),
    ]
}

/// What the served program's HTTP itself answers to a request that it cannot read is no envelope: a status of the 4xx kind and no body, which the client reads as `usage`, as its own tests over a listener of their own hold.
///
/// Scenario: the program serves on an empty test database and writes the first token; it is sent a command whose stated length is no number, a read with 120 headers, and a read of a path of 70,000 bytes.
///
/// Expected behavior:
/// - the three are answered 400, 431 and 414, each with no body.
#[tokio::test]
async fn what_the_served_programs_http_itself_answers_is_no_envelope() {
    let test = fresh().await;
    let policy = folder("commands http", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands http", First::Token, &[]);
    let listen = server.listen;
    let path = COMMAND
        .replace("{card}", CARD)
        .replace("{command}", "comment");
    let card = CREATE.to_owned() + "/" + CARD;
    let headers = (0..120).fold(String::new(), |headers, n| {
        headers + &format!("X-Filler-{n}: {n}\r\n")
    });
    let long = "a".repeat(70_000);

    let answers = [
        raw(
            listen,
            &format!(
                "POST {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nContent-Length: many\r\n\r\n"
            ),
        ),
        raw(
            listen,
            &format!(
                "GET {card} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\n{headers}\r\n"
            ),
        ),
        raw(
            listen,
            &format!(
                "GET {CREATE}/{long} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\n\r\n"
            ),
        ),
    ];
    drop(server);
    test.remove().await.unwrap();

    for ((status, body), expected) in answers.iter().zip([400, 431, 414]) {
        assert_eq!(*status, expected, "{body}");
        assert!(body.is_empty(), "{expected}: {body}");
    }
}

/// A card's name that no request of HTTP can carry is the caller's to mend: the command line refuses it `usage` before any call, and never as its own fault.
///
/// Scenario: the program serves on an empty test database and writes the first token; `card show` runs with a card's name of 70,000 letters, which no address of a request can hold.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, with no status in its details, since nothing was sent.
#[tokio::test]
async fn a_card_name_that_no_request_can_carry_is_usage() {
    let test = fresh().await;
    let policy = folder("commands long", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands long", First::Token, &[]);

    let (exit, said) = commanded(&server, &["card", "show", &"a".repeat(70_000)]);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(exit, Some(2), "{}", said["error"]);
    assert_eq!(said["error"]["code"], "usage", "{}", said["error"]);
    assert!(said["error"].get("details").is_none(), "{}", said["error"]);
}

/// Writes `request` to the program at `listen`, as it is, and returns the status that it answers and its body, read to the end of the connection. Its write and its read are each bounded by [`WAIT`].
fn raw(listen: SocketAddr, request: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(listen).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    stream.set_write_timeout(Some(WAIT)).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).unwrap();
    let answer = String::from_utf8_lossy(&answer);
    let status = answer
        .split(' ')
        .nth(1)
        .unwrap_or_default()
        .parse()
        .unwrap_or_default();
    let body = answer
        .split_once("\r\n\r\n")
        .map_or_else(String::new, |(_, body)| body.to_owned());
    (status, body)
}
