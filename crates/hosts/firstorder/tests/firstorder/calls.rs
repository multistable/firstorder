// SPDX-License-Identifier: Apache-2.0
//! What the tests of the endpoints call: a program that serves with its first token, a token that has ended, and a request over HTTP, written byte by byte, with its answer.

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::slice;
use std::str::FromStr;

use access_application::{Store, Token, TokenKind};
use access_domain::Email;
use pg::TestDatabase;
use serde_json::{Value, json};
use wire::board::ActorId;
use wire::{Credentials, policy};

use crate::running::{Running, WAIT};
use crate::serve::{LOOPBACK, VARIABLE, asked, on, serve, started};

/// The schema of what `GET /v1/cards/{card}` answers, as the repository holds it.
pub(crate) const CARD_VIEW: &str = include_str!("../../../../../contracts/card-view.json");

/// The schema of what a command sent to an endpoint answers, as the repository holds it.
pub(crate) const COMMITTED: &str = include_str!("../../../../../contracts/committed.json");

/// A card's id, made by its caller.
pub(crate) const CARD: &str = "00000000-0000-4000-8000-000000000001";

/// Another card's id, made by its caller.
pub(crate) const OTHER: &str = "00000000-0000-4000-8000-000000000002";

/// 1 January 2001, 00:00:00 UTC, in microseconds since the Unix epoch: a token made then has ended by any clock that a test runs under.
const LONG_AGO: i64 = 978_307_200_000_000;

/// A program that serves, with where it listens and the token that it wrote.
pub(crate) struct Served {
    /// The program.
    pub(crate) running: Running,
    /// Where it listens.
    pub(crate) listen: SocketAddr,
    /// The first token, as its file holds it, where it wrote one.
    pub(crate) token: Option<String>,
}

/// Whether a program that a test starts writes the first token.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum First {
    /// It writes it, with `--first-token`.
    Token,
    /// It writes none.
    Nothing,
}

/// Starts `serve` of `policy` on `test`, on a port of the loopback that the system chooses, with `--first-token` where `first` says so and `environment` besides, and returns it with the address that it says that it listens on, once it is ready.
pub(crate) fn served(
    test: &TestDatabase,
    policy: &Path,
    name: &str,
    first: First,
    environment: &[(&str, &str)],
) -> Served {
    let mut command = serve(&on(policy, LOOPBACK).each_ref().map(String::as_str));
    let file = place(name).join("credentials.toml");
    if first == First::Token {
        command.arg("--first-token").arg(&file);
    }
    command.envs(environment.iter().copied());
    test.hand_to(&mut command, VARIABLE);
    let (running, listen) = started(&mut command);
    assert_eq!(asked(listen, "/readyz"), 200);
    let token = (first == First::Token).then(|| {
        let credentials: Credentials = toml::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        credentials.token
    });
    Served {
        running,
        listen,
        token,
    }
}

/// Keeps on `test`, which a program has brought to access's shape, a laptop's token of the policy's reporter, `alan@example.com`, made on 1 January 2001, so that it has ended; returns its text, as a request shows it.
pub(crate) async fn ended_token(test: &TestDatabase) -> String {
    let store = access_infrastructure::PostgresStore::new(test.database().clone());
    let address = Email::read(&policy::Email::from_str("alan@example.com").unwrap());
    let token = Token::made(TokenKind::Laptop, &[9; 32]);
    let unit = test.database().fixed(LONG_AGO).begin().await.unwrap();
    let (unit, _) = store.live(unit, slice::from_ref(&address)).await.unwrap();
    let id = ActorId::from_str("00000000-0000-4000-8000-0000000000a1").unwrap();
    let (unit, actor) = store.actor(unit, &address, id).await.unwrap();
    let unit = store
        .keep_token(unit, &token.hash(), actor, TokenKind::Laptop)
        .await
        .unwrap();
    unit.finish().await.unwrap();
    token.written().to_owned()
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
pub(crate) fn http(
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
pub(crate) fn request(method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> String {
    let headers = headers
        .iter()
        .fold(String::new(), |written, (name, value)| {
            written + name + ": " + value + "\r\n"
        });
    format!(
        "{method} {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{headers}\r\n{body}",
        body.len()
    )
}

/// Reads the whole answer on `stream`: its status and its JSON.
pub(crate) fn answer(stream: &mut TcpStream) -> (u16, Value) {
    let mut text = String::new();
    stream.read_to_string(&mut text).unwrap();
    parsed(&text)
}

/// Reads the whole answer on `stream` of a server that answered before it read all that was sent, and closed: up to the connection's end or its reset, whichever comes.
///
/// A socket closed with bytes that it never read ends in a reset, not an end, and the reset may come before or after the test reads the answer that went ahead of it: so a reset ends the reading as an end does, and the answer must still be whole, its JSON read to its last byte.
pub(crate) fn answer_unread(stream: &mut TcpStream) -> (u16, Value) {
    let mut bytes = Vec::new();
    let mut buffer = [0; 8192];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => bytes.extend_from_slice(&buffer[..read]),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) if error.kind() == ErrorKind::ConnectionReset => break,
            Err(error) => panic!("The answer was not read: {error}."),
        }
    }
    parsed(&String::from_utf8(bytes).unwrap())
}

/// Returns the status and the JSON of the answer `text`, which must be whole.
fn parsed(text: &str) -> (u16, Value) {
    let status = text.split(' ').nth(1).unwrap().parse().unwrap();
    let (_, body) = text.split_once("\r\n\r\n").unwrap();
    (status, serde_json::from_str(body).unwrap())
}

/// Returns the headers of a call by `token`, under the key `key` where there is one.
pub(crate) fn by(token: &str, key: Option<&str>) -> Vec<(&'static str, String)> {
    let mut headers = vec![("Authorization", format!("Bearer {token}"))];
    if let Some(key) = key {
        headers.push(("Idempotency-Key", key.to_owned()));
    }
    headers
}

/// Returns `headers` as the pairs that [`http`] takes.
pub(crate) fn pairs<'a>(headers: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
    headers
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect()
}

/// Creates the card `id` on the board `board`, titled `title`, by `token` under the key `key`, and returns what it answers.
pub(crate) fn create(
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
pub(crate) fn read(listen: SocketAddr, token: &str, card: &str) -> (u16, Value) {
    http(
        listen,
        "GET",
        &format!("/v1/cards/{card}"),
        &pairs(&by(token, None)),
        "",
    )
}

/// Returns whether the committed schema `schema` admits `answer`.
pub(crate) fn admitted(schema: &str, answer: &Value) -> bool {
    let schema: Value = serde_json::from_str(schema).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(answer)
}
