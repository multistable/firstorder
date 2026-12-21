// SPDX-License-Identifier: Apache-2.0
//! The board's endpoints, as `serve` answers them: asked over HTTP of the built program, on a test database of its own, by the caller whose token `--first-token` wrote.

use std::io::Write;
use std::net::{Shutdown, TcpStream};

use serde_json::json;
use wire::endpoints::LIMIT;

use crate::calls::{
    CARD, CARD_VIEW, COMMITTED, First, OTHER, Served, admitted, answer, by, create, http, pairs,
    read, request, served,
};
use crate::policy::folder;
use crate::running::WAIT;
use crate::serve::{fresh, stopped};

/// A call that shows no live token reads nothing and writes nothing, whatever it asks.
///
/// Scenario: the program serves on an empty test database and writes the first token; the card 1 is created by it; then the card 1 is read with no token, and with a text that is no token of ours; the card 2 is created with no token; last, the cards 1 and 2 are read by the first token.
///
/// Expected behavior:
/// - each call without a live token is answered 401 `not_signed_in`, in an envelope that the contract admits, with no card in it;
/// - the card 1 is at its revision 1, and no card 2 exists: 404 `no_card`.
#[tokio::test]
async fn a_call_with_no_live_token_reads_and_writes_nothing() {
    let test = fresh().await;
    let policy = folder("endpoints no token", "OPS", "grace@example.com");
    let server = served(&test, &policy, "no token", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let (listen, path) = (server.listen, format!("/v1/cards/{CARD}"));
    create(listen, &token, "create-1", CARD, "fo", "Export the log");

    let unsigned = [
        http(listen, "GET", &path, &[], ""),
        http(
            listen,
            "GET",
            &path,
            &[("Authorization", "Bearer fo_laptop_not-a-token")],
            "",
        ),
        http(
            listen,
            "POST",
            "/v1/cards",
            &[("Idempotency-Key", "create-2")],
            &json!({ "id": OTHER, "title": "Unsigned", "board": "fo", "tags": [] }).to_string(),
        ),
    ];
    let (_, first) = read(listen, &token, CARD);
    let other = read(listen, &token, OTHER);
    drop(server);
    test.remove().await.unwrap();

    for (status, answer) in &unsigned {
        assert_eq!(*status, 401, "{answer}");
        assert_eq!(answer["error"]["code"], "not_signed_in", "{answer}");
        assert!(admitted(COMMITTED, answer), "{answer}");
        assert!(answer.get("result").is_none(), "{answer}");
    }
    assert_eq!(first["result"]["revision"], 1, "{first}");
    assert_eq!(
        (other.0, &other.1["error"]["code"]),
        (404, &json!("no_card"))
    );
}

/// A card reads alike by its id and by its key, and its view is all of the card but what a person decided, shown as its gate.
///
/// Scenario: the program serves on an empty test database; the card 1 is created on the board `ops`; it is read by its id, then by the key that the first read answers.
///
/// Expected behavior:
/// - both reads answer 200 with one view, which the contract admits;
/// - its key is the board's prefix, `OPS`, `-` and its number, 1; it holds the title, the role `intake`, the gate `untyped`, and no `decision`.
#[tokio::test]
async fn a_card_reads_alike_by_its_id_and_its_key() {
    let test = fresh().await;
    let policy = folder("endpoints alike", "OPS", "grace@example.com");
    let server = served(&test, &policy, "alike", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let created = create(
        server.listen,
        &token,
        "create-1",
        CARD,
        "ops",
        "Export the log",
    );

    let by_id = read(server.listen, &token, CARD);
    let key = by_id.1["result"]["key"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let by_key = read(server.listen, &token, &key);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(created.0, 200, "{}", created.1);
    assert_eq!((by_id.0, by_key.0), (200, 200), "{}", by_key.1);
    assert_eq!(by_id.1, by_key.1);
    assert!(admitted(CARD_VIEW, &by_id.1), "{}", by_id.1);
    let view = &by_id.1["result"];
    assert_eq!(key, format!("{}-{}", "OPS", 1));
    assert_eq!(
        (&view["title"], &view["role"], &view["gate"]),
        (
            &json!("Export the log"),
            &json!("intake"),
            &json!("untyped")
        )
    );
    assert!(view.get("decision").is_none(), "{view}");
}

/// A command sent again under its key writes once, and is answered as it was the first time, though the first answer was lost.
///
/// Scenario: the program serves on an empty test database; the card 1 is created; the comment 1 is sent to it under the key `comment-1`, twice; the comment 2 is written under the key `comment-2` on a connection that is shut once the request is written, before any answer, then sent again under that key; last, the card is read.
///
/// Expected behavior:
/// - the two answers of the comment 1 are one, 200, and the contract admits it;
/// - the comment 2, sent again, is answered 200;
/// - the card holds two comments, and its revision is 3: one line for its creation and one for each comment.
#[tokio::test]
async fn a_command_sent_again_under_its_key_writes_once() {
    let test = fresh().await;
    let policy = folder("endpoints once", "OPS", "grace@example.com");
    let server = served(&test, &policy, "once", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let listen = server.listen;
    create(listen, &token, "create-1", CARD, "fo", "Export the log");
    let comment = |n: u8| {
        json!({ "comment": format!("00000000-0000-4000-8000-0000000000c{n}"), "body": "Words." })
            .to_string()
    };
    let path = format!("/v1/cards/{CARD}/comment");

    let first = http(
        listen,
        "POST",
        &path,
        &pairs(&by(&token, Some("comment-1"))),
        &comment(1),
    );
    let again = http(
        listen,
        "POST",
        &path,
        &pairs(&by(&token, Some("comment-1"))),
        &comment(1),
    );
    let mut lost = TcpStream::connect(listen).unwrap();
    write!(
        lost,
        "{}",
        request(
            "POST",
            &path,
            &pairs(&by(&token, Some("comment-2"))),
            &comment(2)
        )
    )
    .unwrap();
    lost.shutdown(Shutdown::Both).unwrap();
    drop(lost);
    let resent = http(
        listen,
        "POST",
        &path,
        &pairs(&by(&token, Some("comment-2"))),
        &comment(2),
    );
    let (_, card) = read(listen, &token, CARD);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(first.0, 200, "{}", first.1);
    assert_eq!(first, again);
    assert!(admitted(COMMITTED, &first.1), "{}", first.1);
    assert_eq!(resent.0, 200, "{}", resent.1);
    assert_eq!(
        card["result"]["comments"].as_array().map(Vec::len),
        Some(2),
        "{card}"
    );
    assert_eq!(card["result"]["revision"], 3, "{card}");
}

/// The server prints no token and no words of a request, at its most talkative level.
///
/// Scenario: the program serves on an empty test database with `RUST_LOG=trace`; the card 1 is created by the first token with a title of marked words, read, and sent a comment of marked words; a call shows a made-up token; the program is stopped.
///
/// Expected behavior:
/// - neither stream holds the token, the made-up token, or either marked word;
/// - standard output holds the program's one line, and standard error nothing.
#[tokio::test]
async fn the_server_prints_no_token_and_no_words() {
    let test = fresh().await;
    let policy = folder("endpoints quiet", "OPS", "grace@example.com");
    let server = served(
        &test,
        &policy,
        "quiet",
        First::Token,
        &[("RUST_LOG", "trace")],
    );
    let token = server.token.clone().unwrap();
    let listen = server.listen;
    let made_up = "fo_laptop_madeupmadeupmadeupmadeupmadeupmadeupmad";

    create(
        listen,
        &token,
        "create-1",
        CARD,
        "fo",
        "Tapirwords in the title",
    );
    read(listen, &token, CARD);
    http(
        listen,
        "POST",
        &format!("/v1/cards/{CARD}/comment"),
        &pairs(&by(&token, Some("comment-1"))),
        &json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Okapiwords in the comment." }).to_string(),
    );
    http(
        listen,
        "GET",
        &format!("/v1/cards/{CARD}"),
        &[("Authorization", &format!("Bearer {made_up}"))],
        "",
    );
    let output = {
        let Served { running, .. } = server;
        let sent = std::process::Command::new("kill")
            .args(["-TERM".to_owned(), running.id().to_string()])
            .status()
            .unwrap();
        assert!(sent.success());
        running.output()
    };
    test.remove().await.unwrap();

    let printed = [
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    ]
    .concat();
    for secret in [token.as_str(), made_up, "Tapirwords", "Okapiwords"] {
        assert!(!printed.contains(secret), "{printed}");
    }
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().count(),
        1,
        "{printed}"
    );
    assert!(output.stderr.is_empty(), "{printed}");
}

/// A command is judged by the policy that the store holds when it is sent: one that another program kept since judges it, with no restart.
///
/// Scenario: on one test database, a first program serves a policy whose board `ops` has the prefix `OPS`, writes the first token, and is asked to read the card 1, which no one created; a second program then serves a policy whose board `ops` has the prefix `OPX`, and keeps it; the first program is asked to create the card 1 on `ops`, then to read it.
///
/// Expected behavior:
/// - the first read is 404 `no_card`;
/// - the first program then answers the card's key with the prefix of the policy kept last, `OPX`;
/// - the second answers the same view.
#[tokio::test]
async fn a_command_is_judged_by_the_policy_kept_last() {
    let test = fresh().await;
    let first_policy = folder("endpoints first policy", "OPS", "grace@example.com");
    let second_policy = folder("endpoints second policy", "OPX", "grace@example.com");
    let first = served(&test, &first_policy, "first policy", First::Token, &[]);
    let token = first.token.clone().unwrap();
    let before = read(first.listen, &token, CARD);
    let second = served(&test, &second_policy, "second policy", First::Nothing, &[]);

    let created = create(
        first.listen,
        &token,
        "create-1",
        CARD,
        "ops",
        "Export the log",
    );
    let (_, by_first) = read(first.listen, &token, CARD);
    let (_, by_second) = read(second.listen, &token, CARD);
    drop((first, second));
    test.remove().await.unwrap();

    assert_eq!(
        (before.0, &before.1["error"]["code"]),
        (404, &json!("no_card"))
    );
    assert_eq!(created.0, 200, "{}", created.1);
    assert_eq!(
        by_first["result"]["key"],
        format!("{}-{}", "OPX", 1),
        "{by_first}"
    );
    assert_eq!(by_first, by_second);
}

/// Each refusal answers the HTTP status of its class, in an envelope that the contract admits, whatever endpoint refuses it.
///
/// Scenario: the program serves on an empty test database and the card 1 is created; then are sent: a call with no token; a read of a card that no one created; a command that this program does not know; a comment with no key; a key given again with another command; a path that no endpoint holds; a method that its path does not take.
///
/// Expected behavior:
/// - they answer 401 `not_signed_in`, 404 `no_card`, 422 `bad_request`, 422 `bad_key`, 409 `key_reused`, 422 `bad_request` and 422 `bad_request`, each with a fix;
/// - the contract admits each.
#[tokio::test]
async fn each_refusal_answers_its_classs_status() {
    let test = fresh().await;
    let policy = folder("endpoints statuses", "OPS", "grace@example.com");
    let server = served(&test, &policy, "statuses", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let listen = server.listen;
    create(listen, &token, "create-1", CARD, "fo", "Export the log");
    let signed = by(&token, None);
    let keyed = by(&token, Some("create-1"));
    let comment =
        json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." }).to_string();

    let answers = [
        http(listen, "GET", &format!("/v1/cards/{CARD}"), &[], ""),
        read(listen, &token, OTHER),
        http(
            listen,
            "POST",
            &format!("/v1/cards/{CARD}/frobnicate"),
            &pairs(&keyed),
            "{}",
        ),
        http(
            listen,
            "POST",
            &format!("/v1/cards/{CARD}/comment"),
            &pairs(&signed),
            &comment,
        ),
        http(
            listen,
            "POST",
            &format!("/v1/cards/{CARD}/comment"),
            &pairs(&keyed),
            &comment,
        ),
        http(listen, "GET", "/v1/boards", &pairs(&signed), ""),
        http(
            listen,
            "DELETE",
            &format!("/v1/cards/{CARD}"),
            &pairs(&signed),
            "",
        ),
    ];
    drop(server);
    test.remove().await.unwrap();

    let read: Vec<(u16, &str)> = answers
        .iter()
        .map(|(status, answer)| {
            (
                *status,
                answer["error"]["code"].as_str().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            (401, "not_signed_in"),
            (404, "no_card"),
            (422, "bad_request"),
            (422, "bad_key"),
            (409, "key_reused"),
            (422, "bad_request"),
            (422, "bad_request"),
        ]
    );
    for (_, answer) in &answers {
        assert!(admitted(COMMITTED, answer), "{answer}");
        assert!(answer["fix"].is_string(), "{answer}");
    }
}

/// A body past its endpoint's limit is refused before it is read: one whose stated length is past it before any byte comes, and one whose length is not stated at its first byte past it.
///
/// Scenario: the program serves on an empty test database; a create states a length one byte past the limit and sends no byte of its body, and the answer is read while the connection stays open; then a create sends its body in chunks, past the limit.
///
/// Expected behavior:
/// - the first is answered within the test's wait, though no byte of the body came: 422 `bad_request`;
/// - the second is answered 422 `bad_request`;
/// - neither card exists.
#[tokio::test]
async fn a_body_past_its_endpoints_limit_is_refused_unread() {
    let test = fresh().await;
    let policy = folder("endpoints limit", "OPS", "grace@example.com");
    let server = served(&test, &policy, "limit", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let listen = server.listen;

    let mut stated = TcpStream::connect(listen).unwrap();
    stated.set_read_timeout(Some(WAIT)).unwrap();
    write!(
        stated,
        "POST /v1/cards HTTP/1.1\r\nHost: firstorder\r\nAuthorization: Bearer {token}\r\nIdempotency-Key: create-1\r\nContent-Length: {}\r\n\r\n",
        LIMIT + 1
    )
    .unwrap();
    let unread = answer(&mut stated);
    let mut chunked = TcpStream::connect(listen).unwrap();
    chunked.set_read_timeout(Some(WAIT)).unwrap();
    write!(
        chunked,
        "POST /v1/cards HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nAuthorization: Bearer {token}\r\nIdempotency-Key: create-2\r\nTransfer-Encoding: chunked\r\n\r\n"
    )
    .unwrap();
    let chunk = " ".repeat(64 * 1024);
    for _ in 0..=LIMIT / chunk.len() {
        if write!(chunked, "{:x}\r\n{chunk}\r\n", chunk.len()).is_err() {
            break;
        }
    }
    let _ = write!(chunked, "0\r\n\r\n");
    let streamed = answer(&mut chunked);
    let card = read(listen, &token, CARD);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(
        (unread.0, &unread.1["error"]["code"]),
        (422, &json!("bad_request")),
        "{}",
        unread.1
    );
    assert_eq!(
        (streamed.0, &streamed.1["error"]["code"]),
        (422, &json!("bad_request")),
        "{}",
        streamed.1
    );
    assert_eq!(card.0, 404, "{}", card.1);
}

/// A store that went away answers that it is busy, 503, with no words of the driver's, and the program goes on serving.
///
/// Scenario: the program serves on a test database and writes the first token; the test database is then removed; the card 1 is read, then created.
///
/// Expected behavior:
/// - both are answered 503 `busy`, of the class `transient`, worth trying again, in an envelope that the contract admits;
/// - the program stops on a request to end, with exit 0.
#[tokio::test]
async fn a_store_that_went_away_answers_busy() {
    let test = fresh().await;
    let policy = folder("endpoints away", "OPS", "grace@example.com");
    let server = served(&test, &policy, "away", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let listen = server.listen;
    test.remove().await.unwrap();

    let answers = [
        read(listen, &token, CARD),
        create(listen, &token, "create-1", CARD, "fo", "Export the log"),
    ];
    let (exit, line) = stopped(server.running, "TERM");

    for (status, answer) in &answers {
        assert_eq!(*status, 503, "{answer}");
        assert_eq!(
            (
                &answer["error"]["code"],
                &answer["error"]["class"],
                &answer["error"]["retryable"]
            ),
            (&json!("busy"), &json!("transient"), &json!(true)),
            "{answer}"
        );
        assert!(admitted(COMMITTED, answer), "{answer}");
    }
    assert_eq!(exit, Some(0), "{line}");
}
