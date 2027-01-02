// SPDX-License-Identifier: Apache-2.0
//! The flow's endpoints, the board's and landing's, served in a test's own process, at a free port of this machine, and asked over HTTP, with the keys that know the attempt tokens of a test. The built program serves them too, whose tests are in `firstorder`, in `endpoints/runners.rs`, `endpoints/every.rs` and `serve/deliveries.rs`.

use std::future::{Future, ready};
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use access_domain::{Token, TokenType};
use axum::Router;
use firstorder_http::testing::of_http_alone;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use wire::Time;
use wire::access::{KeyId, KnownKeys, Signature, Signatures, Unsigned};

/// The longest that a test waits for what it asked: past it the test fails by its own words, since the runner ends it only a second later.
pub(crate) const WAIT: Duration = Duration::from_secs(3);

/// The id of the key that signs the tests' attempt tokens.
pub(crate) const KEY: &str = "key-of-the-tests-of-a-claim-0123456789_ABCD";

/// Keys that sign as a test's first claim is signed, whatever is signed: by [`KEY`], with a signature whose bytes are each 1; and that take that signature by that key, and no other.
#[derive(Clone)]
pub(crate) struct Known {
    /// The id of the key.
    key: KeyId,
    /// Whether it signs.
    signs: bool,
}

impl Known {
    /// Returns the keys.
    pub(crate) fn new() -> Self {
        Self {
            key: KeyId::read(KEY).unwrap(),
            signs: true,
        }
    }

    /// Returns keys that take the same signature, and sign nothing.
    pub(crate) fn unsigning() -> Self {
        Self {
            signs: false,
            ..Self::new()
        }
    }
}

impl Signatures for Known {
    fn signing_key(&self) -> &KeyId {
        &self.key
    }

    fn sign(&self, _: &[u8]) -> impl Future<Output = Result<Signature, Unsigned>> + Send {
        let made = Signature::new([1; 64]);
        ready(self.signs.then_some(made).ok_or(Unsigned))
    }
}

impl KnownKeys for Known {
    fn holds(&self, key: &KeyId, _: &[u8], signature: &Signature) -> bool {
        *key == self.key && *signature.bytes() == [1; 64]
    }
}

/// Serves `endpoints` while `asking` asks them at the address that it is handed, and returns what it returns.
pub(crate) async fn served<T: Send + 'static>(
    endpoints: Router,
    asking: impl FnOnce(SocketAddr) -> T + Send + 'static,
) -> T {
    let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let listen = socket.local_addr().unwrap();
    let asking = tokio::task::spawn_blocking(move || asking(listen));
    tokio::select! {
        said = asking => said.unwrap(),
        ended = axum::serve(socket, endpoints) => panic!("the server ended: {ended:?}"),
    }
}

/// Returns the instant that `text` writes.
pub(crate) fn time(text: &str) -> Time {
    serde_json::from_value(json!(text)).unwrap()
}

/// Returns the token of the type `type`, of the organisation `org`, whose random bytes are each `byte`.
pub(crate) fn token(r#type: TokenType, org: &str, byte: u8) -> Token {
    Token::made(r#type, &org.parse().unwrap(), &[byte; 32])
}

/// Returns the address of the call `name` of the pool `pool` of the organisation `org`, each as the address writes it.
pub(crate) fn address(org: &str, pool: &str, name: &str) -> String {
    format!("/v1/orgs/{org}/pools/{pool}/runner/{name}")
}

/// Sends to `listen` the head of a request that asks `asks`, its method and its path, shows `shown`, where that is a text, and holds the lines `more`; and `body` after it, all in one write: a server that refuses by the head alone closes the connection, and what is written after that resets it, and the answer is lost. Returns the connection, on which the answer comes.
fn begun(listen: SocketAddr, asks: &str, shown: Option<&str>, more: &str, body: &str) -> TcpStream {
    let mut stream = TcpStream::connect(listen).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    stream.set_write_timeout(Some(WAIT)).unwrap();
    let shown = shown.map_or_else(String::new, |shown| {
        format!("Authorization: Bearer {shown}\r\n")
    });
    let request = format!(
        "{asks} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nContent-Type: application/json\r\n{shown}{more}\r\n{body}"
    );
    stream.write_all(request.as_bytes()).unwrap();
    stream
}

/// Asks for `path` at `listen`, showing `shown`, with no body, and returns the status and the JSON that it answers.
pub(crate) fn get(listen: SocketAddr, path: &str, shown: Option<&str>) -> (u16, Value) {
    answered(begun(listen, &format!("GET {path}"), shown, "", ""))
}

/// Sends `body` to `path` at `listen`, showing `shown`, and returns the connection, on which the answer comes.
pub(crate) fn sent(listen: SocketAddr, path: &str, shown: Option<&str>, body: &str) -> TcpStream {
    let length = format!("Content-Length: {}\r\n", body.len());
    begun(listen, &format!("POST {path}"), shown, &length, body)
}

/// Sends `body` to `path` at `listen`, showing `shown`, and returns the status and the JSON that it answers.
pub(crate) fn post(
    listen: SocketAddr,
    path: &str,
    shown: Option<&str>,
    body: &str,
) -> (u16, Value) {
    answered(sent(listen, path, shown, body))
}

/// Sends `body` to `path` at `listen`, showing `shown`, as a command under the key `key`, and returns the status and the JSON that it answers.
pub(crate) fn command(
    listen: SocketAddr,
    path: &str,
    shown: &str,
    key: &str,
    body: &str,
) -> (u16, Value) {
    let more = format!(
        "Idempotency-Key: {key}\r\nContent-Length: {}\r\n",
        body.len()
    );
    let asks = format!("POST {path}");
    answered(begun(listen, &asks, Some(shown), &more, body))
}

/// The line by which the head of a request says that it makes an object.
pub(crate) const MAKES: &str = "If-None-Match: *\r\n";

/// Returns [`MAKES`] for a request that asks `asks`, its method and its path, by a `PUT`, each of which makes an object here; and no line for any other.
fn making(asks: &str) -> &'static str {
    if asks.starts_with("PUT ") { MAKES } else { "" }
}

/// Sends `body` to `path` at `listen` beside `headers`, showing no token, and returns the status and the JSON that it answers.
pub(crate) fn posted(
    listen: SocketAddr,
    path: &str,
    headers: &[(&str, String)],
    body: &str,
) -> (u16, Value) {
    let length = format!("Content-Length: {}\r\n", body.len());
    let more = headers.iter().fold(length, |lines, (name, value)| {
        lines + name + ": " + value + "\r\n"
    });
    answered(begun(listen, &format!("POST {path}"), None, &more, body))
}

/// Sends `body` by a `PUT` of `path` at `listen`, showing `shown`, which says that it makes an object, and returns the status and the JSON that it answers.
pub(crate) fn put(listen: SocketAddr, path: &str, shown: Option<&str>, body: &str) -> (u16, Value) {
    put_saying(listen, path, shown, MAKES, body)
}

/// Sends `body` by a `PUT` of `path` at `listen`, showing `shown`, whose head holds the lines `says`, and returns the status and the JSON that it answers.
pub(crate) fn put_saying(
    listen: SocketAddr,
    path: &str,
    shown: Option<&str>,
    says: &str,
    body: &str,
) -> (u16, Value) {
    let more = format!("{says}Content-Length: {}\r\n", body.len());
    let asks = format!("PUT {path}");
    answered(begun(listen, &asks, shown, &more, body))
}

/// Sends to `listen`, showing `shown`, the head alone of a request that asks `asks`, its method and its path, and states a body of `length` bytes, and returns the status and the JSON that it answers: none comes, and the test fails, where the server waits for the body.
pub(crate) fn stating(
    listen: SocketAddr,
    asks: &str,
    shown: Option<&str>,
    length: usize,
) -> (u16, Value) {
    let stated = format!("{}Content-Length: {length}\r\n", making(asks));
    answered(begun(listen, asks, shown, &stated, ""))
}

/// Returns the status and the JSON of the answer that comes on `stream`, whose fix, where it is a refusal, is held to be true at both doors.
fn answered(mut stream: TcpStream) -> (u16, Value) {
    let mut text = String::new();
    stream.read_to_string(&mut text).unwrap();
    let status = text.split(' ').nth(1).unwrap().parse().unwrap();
    let (_, body) = text.split_once("\r\n\r\n").unwrap();
    let answer = serde_json::from_str(body).unwrap();
    assert_eq!(of_http_alone(&answer), None, "{answer}");
    (status, answer)
}

/// Sends to `listen`, showing `shown`, the head of a request that asks `asks`, its method and its path, and says that its body comes once the server asks for it, and returns the status that the server says first: 100 where it asks for the body, and its answer's where it answers without.
pub(crate) fn before_its_body(listen: SocketAddr, asks: &str, shown: Option<&str>) -> u16 {
    let makes = making(asks);
    let expecting = format!("{makes}Content-Length: 2\r\nExpect: 100-continue\r\n");
    let stream = begun(listen, asks, shown, &expecting, "");
    let mut first = String::new();
    BufReader::new(stream).read_line(&mut first).unwrap();
    first.split(' ').nth(1).unwrap().parse().unwrap()
}
