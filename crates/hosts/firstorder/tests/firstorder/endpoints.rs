// SPDX-License-Identifier: Apache-2.0
//! The board's endpoints, as `serve` answers them: asked over HTTP of the built program, on a test database of its own, by the caller whose token `--first-token` wrote.

use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};

use pg::TestDatabase;
use serde_json::{Value, json};
use wire::Credentials;
use wire::endpoints::LIMIT;

use crate::policy::folder;
use crate::running::{Running, WAIT};
use crate::serve::{VARIABLE, asked, free, fresh, on, serve, stopped};

/// The schema of what `GET /v1/cards/{card}` answers, as the repository holds it.
const CARD_VIEW: &str = include_str!("../../../../../contracts/card-view.json");

/// The schema of what a command sent to an endpoint answers, as the repository holds it.
const COMMITTED: &str = include_str!("../../../../../contracts/committed.json");

/// A card's id, made by its caller.
const CARD: &str = "00000000-0000-4000-8000-000000000001";

/// Another card's id, made by its caller.
const OTHER: &str = "00000000-0000-4000-8000-000000000002";

/// A program that serves, with where it listens and the token that it wrote.
struct Served {
    /// The program.
    running: Running,
    /// Where it listens.
    listen: SocketAddr,
    /// The first token, as its file holds it, where it wrote one.
    token: Option<String>,
}

/// Starts `serve` of `policy` on `test`, with `--first-token` where `first` is true and `environment` besides, and returns it once it is ready.
fn served(
    test: &TestDatabase,
    policy: &Path,
    name: &str,
    first: bool,
    environment: &[(&str, &str)],
) -> Served {
    let listen = free();
    let mut command = serve(&on(policy, listen).each_ref().map(String::as_str));
    let file = place(name).join("credentials.toml");
    if first {
        command.arg("--first-token").arg(&file);
    }
    command.envs(environment.iter().copied());
    test.hand_to(&mut command, VARIABLE);
    let mut running = Running::spawn(&mut command);
    assert_eq!(asked(&mut running, listen, "/readyz"), Some(200));
    let token = first.then(|| {
        let credentials: Credentials = toml::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        credentials.token
    });
    Served {
        running,
        listen,
        token,
    }
}

/// Returns an empty folder of its own for the files of the test `name`.
fn place(name: &str) -> PathBuf {
    let place = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("firstorder-endpoints")
        .join(name);
    if place.exists() {
        fs::remove_dir_all(&place).unwrap();
    }
    fs::create_dir_all(&place).unwrap();
    place
}

/// Sends `method` to `path` at `listen` with `headers` and `body`, and returns the status and the JSON that it answers. Its write and its read are each bounded by [`WAIT`].
fn http(
    listen: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> (u16, Value) {
    let mut stream = TcpStream::connect(listen).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    stream.set_write_timeout(Some(WAIT)).unwrap();
    write!(stream, "{}", request(method, path, headers, body)).unwrap();
    answer(&mut stream)
}

/// Returns the text of a request of `method` to `path`, with `headers`, and `body` of a stated length.
fn request(method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> String {
    let headers: String = headers
        .iter()
        .map(|(name, value)| format!("{name}: {value}\r\n"))
        .collect();
    format!(
        "{method} {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{headers}\r\n{body}",
        body.len()
    )
}

/// Reads the whole answer on `stream`: its status and its JSON.
fn answer(stream: &mut TcpStream) -> (u16, Value) {
    let mut text = String::new();
    stream.read_to_string(&mut text).unwrap();
    let status = text.split(' ').nth(1).unwrap().parse().unwrap();
    let (_, body) = text.split_once("\r\n\r\n").unwrap();
    (status, serde_json::from_str(body).unwrap())
}

/// Returns the headers of a call by `token`, under the key `key` where there is one.
fn by(token: &str, key: Option<&str>) -> Vec<(&'static str, String)> {
    let mut headers = vec![("Authorization", format!("Bearer {token}"))];
    if let Some(key) = key {
        headers.push(("Idempotency-Key", key.to_owned()));
    }
    headers
}

/// Returns `headers` as the pairs that [`http`] takes.
fn pairs<'a>(headers: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
    headers
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect()
}

/// Creates the card `id` on the board `board`, titled `title`, by `token` under the key `key`, and returns what it answers.
fn create(
    listen: SocketAddr,
    token: &str,
    key: &str,
    id: &str,
    board: &str,
    title: &str,
) -> (u16, Value) {
    let body = json!({ "id": id, "title": title, "board": board, "tags": [] }).to_string();
    http(
        listen,
        "POST",
        "/v1/cards",
        &pairs(&by(token, Some(key))),
        &body,
    )
}

/// Reads the card that `card` names by `token`, and returns what it answers.
fn read(listen: SocketAddr, token: &str, card: &str) -> (u16, Value) {
    http(
        listen,
        "GET",
        &format!("/v1/cards/{card}"),
        &pairs(&by(token, None)),
        "",
    )
}

/// Returns whether the committed schema `schema` admits `answer`.
fn admitted(schema: &str, answer: &Value) -> bool {
    let schema: Value = serde_json::from_str(schema).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(answer)
}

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
    let server = served(&test, &policy, "no token", true, &[]);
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
    let server = served(&test, &policy, "alike", true, &[]);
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
    let server = served(&test, &policy, "once", true, &[]);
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
    let server = served(&test, &policy, "quiet", true, &[("RUST_LOG", "trace")]);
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
        output.stdout.iter().filter(|byte| **byte == b'\n').count(),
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
    let first = served(&test, &first_policy, "first policy", true, &[]);
    let token = first.token.clone().unwrap();
    let before = read(first.listen, &token, CARD);
    let second = served(&test, &second_policy, "second policy", false, &[]);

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
    let server = served(&test, &policy, "statuses", true, &[]);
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
    let server = served(&test, &policy, "limit", true, &[]);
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
    let server = served(&test, &policy, "away", true, &[]);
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
