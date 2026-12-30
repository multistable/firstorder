// SPDX-License-Identifier: Apache-2.0
//! The endpoints, as `serve` answers them, the board's but where it is said: asked over HTTP of the built program, on a test database of its own, by the first admin of the organisation `local`, whose token `org create` wrote. What they answer by the organisation that the address names is in `organisations`, and what each endpoint of the table answers a live token of another, and a request that it refuses for its form, in `every`; what the read of an organisation's settings answers in `settings`, what the reads of its tags answer in `tags`, what the read of its whole policy answers in `policy`, what the list of its open cards answers in `listed`, what a page of the feed answers in `feed`, what a board that the policy closes tells by any of them in `closed`, what they answer an automation in `automations`, what they answer the TypeScript client in `typescript`, what they answer a request whose work panics in `panicked`, what is told of one that the store failed in `failed`, what is logged of one that fails once its caller is gone in `gone`, which policy judges a command whose body comes later than its head in `judged`, what the one that makes a pool answers in `pools`, what those of a pool's runner answer in `runners`, and what the router mounts, against the table that declares it, in `mounted`.

mod automations;
mod closed;
mod every;
mod failed;
mod feed;
mod gone;
mod judged;
mod listed;
mod mounted;
mod organisations;
mod panicked;
mod policy;
mod pools;
pub(crate) mod runners;
mod settings;
mod tags;
mod typescript;

use std::io::Write;
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::thread;

use serde_json::{Value, json};
use wire::endpoints::LIMIT;

use crate::calls::{
    BETA, CARD, CARD_VIEW, COMMITTED, OTHER, answer, answer_unread, by, create, feed_of, http,
    made_up, pairs, read, read_in, request, served, serving, settings_of,
};
use crate::logged::{logged, no_database};
use crate::organisations::policy_kept;
use crate::policy::folder;
use crate::running::WAIT;
use crate::schema::admitted;
use crate::serve::{LOCAL, fresh, stopped_with_errors};

/// A call that shows no live token reads nothing and writes nothing, whatever it asks.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the card 1 is created by it; then the card 1 is read with no token, with a text that is no token of ours, with the first token's text whose checksum's last character is changed, and with a laptop's token of `local`, the organisation of the address, that the program does not keep; the card 2 is created with no token; a command that the program does not know is sent to the card 1 with no token, no key and a body that is no JSON; the card 1 is read with no token at an address whose organisation is a text that is no id, and at the address of `beta` with the text whose checksum was changed; last, the cards 1 and 2 are read by the first token.
///
/// Expected behavior:
/// - each call without a live token is answered 401 `not_signed_in`, whatever its address gives for the organisation, in an envelope that the contract admits, with no card in it;
/// - the card 1 is at its revision 1, and no card 2 exists: 404 `no_card`.
#[tokio::test]
async fn a_call_with_no_live_token_reads_and_writes_nothing() {
    let test = fresh().await;
    let policy = folder("endpoints no token", "OPS", "grace@example.com");
    let server = served(&test, &policy, "no token", &[]);
    let token = server.token.clone();
    let (listen, path) = (server.listen, format!("/v1/orgs/local/cards/{CARD}"));
    create(listen, &token, "create-1", CARD, "fo", "Export the log");
    let mut summed = token.clone();
    let last = summed.pop().unwrap();
    summed.push(if last == 'A' { 'B' } else { 'A' });
    let stranger = made_up(LOCAL);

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
            "GET",
            &path,
            &[("Authorization", &format!("Bearer {summed}"))],
            "",
        ),
        read(listen, &stranger, CARD),
        http(
            listen,
            "POST",
            "/v1/orgs/local/cards",
            &[("Idempotency-Key", "create-2")],
            &json!({ "id": OTHER, "title": "Unsigned", "board": "fo", "tags": [] }).to_string(),
        ),
        http(
            listen,
            "POST",
            &format!("/v1/orgs/local/cards/{CARD}/frobnicate"),
            &[],
            "no JSON",
        ),
        http(
            listen,
            "GET",
            &format!("/v1/orgs/No-Id/cards/{CARD}"),
            &[],
            "",
        ),
        read_in(BETA, listen, &summed, CARD),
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
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the card 1 is created on the board `ops`; it is read by its id, then by the key that the first read answers.
///
/// Expected behavior:
/// - both reads answer 200 with one view, which the contract admits;
/// - its key is the board's prefix, `OPS`, `-` and its number, 1; it holds the title, the role `intake`, the gate `untyped`, and no `decision`.
#[tokio::test]
async fn a_card_reads_alike_by_its_id_and_its_key() {
    let test = fresh().await;
    let policy = folder("endpoints alike", "OPS", "grace@example.com");
    let server = served(&test, &policy, "alike", &[]);
    let token = server.token.clone();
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
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the card 1 is created; the comment 1 is sent to it under the key `comment-1`, twice; the comment 2 is written under the key `comment-2`, with `Expect: 100-continue`, on a connection that is shut once the request is written, before any answer, so that the server, which reads no body until the request's work asks for it, meets the shut connection while the work runs; the card is read until it holds the comment 2, 200 times at most; then the comment 2 is sent again under its key; last, the card is read.
///
/// Expected behavior:
/// - the two answers of the comment 1 are one, 200, and the contract admits it;
/// - the card holds the comment 2 before it is sent again, at the revision 3, within 200 reads: the request whose caller went ran to its end;
/// - the comment 2, sent again, is answered 200 as kept at that revision;
/// - the card still holds two comments, at its revision 3: one line for its creation and one for each comment.
#[tokio::test]
async fn a_command_sent_again_under_its_key_writes_once() {
    let test = fresh().await;
    let policy = folder("endpoints once", "OPS", "grace@example.com");
    let server = served(&test, &policy, "once", &[]);
    let token = server.token.clone();
    let listen = server.listen;
    create(listen, &token, "create-1", CARD, "fo", "Export the log");
    let comment = |n: u8| {
        json!({ "comment": format!("00000000-0000-4000-8000-0000000000c{n}"), "body": "Words." })
            .to_string()
    };
    let path = format!("/v1/orgs/local/cards/{CARD}/comment");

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
    let sent = by(&token, Some("comment-2"));
    let mut headers = pairs(&sent);
    headers.push(("Expect", "100-continue"));
    write!(lost, "{}", request("POST", &path, &headers, &comment(2))).unwrap();
    lost.shutdown(Shutdown::Both).unwrap();
    drop(lost);
    let before = written(listen, &token, 3);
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
    assert_eq!(before["result"]["revision"], 3, "{before}");
    assert_eq!(resent.0, 200, "{}", resent.1);
    assert_eq!(resent.1["result"]["revision"], 3, "{}", resent.1);
    assert_eq!(
        card["result"]["comments"].as_array().map(Vec::len),
        Some(2),
        "{card}"
    );
    assert_eq!(card["result"]["revision"], 3, "{card}");
}

/// How many times the card is read, at most, while a test waits for a write to it.
const READS: u32 = 200;

/// Reads the card 1 by `token` until its revision is `revision`, [`READS`] times at most, and returns the last answer.
fn written(listen: SocketAddr, token: &str, revision: u32) -> Value {
    let mut card = Value::Null;
    for _ in 0..READS {
        card = read(listen, token, CARD).1;
        if card["result"]["revision"] == revision {
            break;
        }
        thread::yield_now();
    }
    card
}

/// A command is judged by the policy that the store holds when it is sent: one kept since the program started judges it, with no restart.
///
/// Scenario: on one test database, a first program serves the organisation `local`, made with a policy whose board `ops` has the prefix `OPS`, and is asked to read the card 1, which no one created; a policy whose board `ops` has the prefix `OPX` is then kept there, and a second program serves beside the first; the first program is asked to create the card 1 on `ops`, then to read it.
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
    let first = served(&test, &first_policy, "first policy", &[]);
    let token = first.token.clone();
    let before = read(first.listen, &token, CARD);
    policy_kept(&test, &second_policy).await;
    let (second, second_at) = serving(&test, &[]);

    let created = create(
        first.listen,
        &token,
        "create-1",
        CARD,
        "ops",
        "Export the log",
    );
    let (_, by_first) = read(first.listen, &token, CARD);
    let (_, by_second) = read(second_at, &token, CARD);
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

/// A body past its endpoint's limit is refused before it is read: one whose stated length is past it before any byte comes, and one whose length is not stated at its first byte past it, though it is a create that would be kept were it read whole.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; a create states a length one byte past the limit and sends no byte of its body, and the answer is read while the connection stays open; then a create of the card 1 sends its body in chunks, JSON whose title runs past the limit.
///
/// Expected behavior:
/// - the first is answered within the test's wait, though no byte of the body came: 422 `bad_request`, that its body is past the limit;
/// - the second is answered 422 `bad_request`, that its body was not read whole, past the limit, whether the connection then ends or is reset, as a socket closed with bytes unread may be;
/// - the card 1 does not exist.
#[tokio::test]
async fn a_body_past_its_endpoints_limit_is_refused_unread() {
    let test = fresh().await;
    let policy = folder("endpoints limit", "OPS", "grace@example.com");
    let server = served(&test, &policy, "limit", &[]);
    let token = server.token.clone();
    let listen = server.listen;

    let [unread, streamed] = past_limit(listen, &token);
    let card = read(listen, &token, CARD);
    drop(server);
    test.remove().await.unwrap();

    let said = |answer: &Value| {
        (
            answer["error"]["code"].clone(),
            answer["error"]["message"]
                .as_str()
                .unwrap_or_default()
                .split(':')
                .next()
                .unwrap_or_default()
                .to_owned(),
        )
    };
    assert_eq!(unread.0, 422, "{}", unread.1);
    assert_eq!(
        said(&unread.1),
        (
            json!("bad_request"),
            format!("The body holds more than {LIMIT} bytes, the most that this endpoint reads.")
        )
    );
    assert_eq!(streamed.0, 422, "{}", streamed.1);
    assert_eq!(
        said(&streamed.1),
        (
            json!("bad_request"),
            "The body was not read whole".to_owned()
        )
    );
    assert_eq!(card.0, 404, "{}", card.1);
}

/// Sends by `token` two creates whose bodies are past the limit: one that states a length one byte past it and sends no byte of its body, whose answer is read while the connection stays open, and then the one that [`chunked`] sends; returns what each answers.
pub(crate) fn past_limit(listen: SocketAddr, token: &str) -> [(u16, Value); 2] {
    let mut stated = TcpStream::connect(listen).unwrap();
    stated.set_read_timeout(Some(WAIT)).unwrap();
    write!(
        stated,
        "POST /v1/orgs/local/cards HTTP/1.1\r\nHost: firstorder\r\nAuthorization: Bearer {token}\r\nIdempotency-Key: create-1\r\nContent-Length: {}\r\n\r\n",
        LIMIT + 1
    )
    .unwrap();
    [answer(&mut stated), chunked(listen, token)]
}

/// Sends by `token` a create of the card 1 in chunks, with no stated length: JSON whose title runs past the limit; returns what it answers.
fn chunked(listen: SocketAddr, token: &str) -> (u16, Value) {
    let mut stream = TcpStream::connect(listen).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    write!(
        stream,
        "POST /v1/orgs/local/cards HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nAuthorization: Bearer {token}\r\nIdempotency-Key: create-1\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n"
    )
    .unwrap();
    let title = "a".repeat(64 * 1024);
    let opening = format!(r#"{{"id": "{CARD}", "board": "fo", "tags": [], "title": ""#);
    let pieces = std::iter::once(opening)
        .chain((0..=LIMIT / title.len()).map(|_| title.clone()))
        .chain(std::iter::once(r#""}"#.to_owned()));
    for piece in pieces {
        if write!(stream, "{:x}\r\n{piece}\r\n", piece.len()).is_err() {
            break;
        }
    }
    let _ = write!(stream, "0\r\n\r\n");
    answer_unread(&mut stream)
}

/// A store that went away answers that it is busy, 503, with no words of the driver's, and the program goes on serving, and says why in one log line for each request.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the test database is then removed; the card 1 is read, then created, and the settings of `local` and a page of its feed are read.
///
/// Expected behavior:
/// - the four are answered 503 `busy`, of the class `transient`, worth trying again, in an envelope that the contract admits;
/// - each read's sentence says to ask again and its fix to send it again, and the create's sentence and its fix say to send it again under the same key;
/// - the program stops on a request to end, with exit 0 and its one line;
/// - its standard error holds four lines, one for each request: a log line at `warn`, of a connection that was not made, with Postgres's code for a database that is not there, and no name.
#[tokio::test]
async fn a_store_that_went_away_answers_busy() {
    let test = fresh().await;
    let policy = folder("endpoints away", "OPS", "grace@example.com");
    let server = served(&test, &policy, "away", &[]);
    let token = server.token.clone();
    let listen = server.listen;
    test.remove().await.unwrap();

    let answers = [
        read(listen, &token, CARD),
        create(listen, &token, "create-1", CARD, "fo", "Export the log"),
        settings_of(LOCAL, listen, &token),
        feed_of(LOCAL, listen, &token, ""),
    ];
    let (exit, line, told) = stopped_with_errors(server.running, "TERM");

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
    let asked_again = answers.each_ref().map(|(_, answer)| {
        let sentence = answer["error"]["message"].as_str().unwrap_or_default();
        (
            sentence.ends_with("Ask for it again."),
            sentence.ends_with("Send the same command again under its key."),
        )
    });
    assert_eq!(
        asked_again,
        [(true, false), (false, true), (true, false), (true, false)]
    );
    assert_eq!(
        answers.map(|(_, answer)| answer["fix"].as_str().unwrap_or_default().to_owned()),
        [
            "Send the same request again once the store answers.",
            "Send the same request again, under the same key, once the store answers: the policy kept last judges it.",
            "Send the same request again once the store answers.",
            "Send the same request again once the store answers.",
        ]
    );
    assert_eq!(exit, Some(0), "{line}");
    let told: Vec<Value> = told.iter().map(|line| logged(line)).collect();
    assert_eq!(told, vec![no_database(); 4]);
}
