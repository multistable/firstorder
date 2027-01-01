// SPDX-License-Identifier: Apache-2.0
//! The forge tokens (of an installation) of the program's app, against a stand-in in memory for GitHub that answers what GitHub's documentation says it may answer. Every token and every signature here is made up, and no failed assertion writes one.

mod minted;
mod proof;
mod refused;
mod secrets;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use firstorder_landing_infrastructure::{App, AppClient, AppKey, GitHubTokens};
use landing_domain::{ForgeRights, ForgeToken, InstallationId, RepositoryId, TokenRepositories};
use landing_ports::{ForgeTokens as _, Unminted, Unrevoked};
use outward::{Does, TestServer};
use serde_json::{Value, json};
use wire::Time;
use wire::access::Unsigned;

/// The client id of the tests' app.
const CLIENT: &str = "made-up-client-id";

/// The address of the stand-in, which is in memory whatever the address.
const GITHUB: &str = "http://127.0.0.1";

/// The numbers of the repositories that the tests ask a token to open.
const REPOSITORIES: [u64; 2] = [11, 42];

/// The bytes that the tests' key makes of whatever it signs: as many as a key of 2048 bits makes.
const SIGNATURE: [u8; 256] = [0xfb; 256];

/// A key of the app that signs whatever it is handed with [`SIGNATURE`], or nothing at all, and keeps what it was handed.
#[derive(Clone)]
struct MadeUpKey {
    /// What it makes of a message.
    makes: Result<Vec<u8>, Unsigned>,
    /// Each message that it was handed, in order.
    handed: Arc<Mutex<Vec<String>>>,
}

impl MadeUpKey {
    /// Returns a key that makes `makes` of each message.
    fn making(makes: Result<Vec<u8>, Unsigned>) -> Self {
        Self {
            makes,
            handed: Arc::default(),
        }
    }
}

impl AppKey for MadeUpKey {
    fn sign(&self, message: &[u8]) -> impl Future<Output = Result<Vec<u8>, Unsigned>> + Send {
        let message = String::from_utf8(message.to_vec()).unwrap();
        self.handed.lock().unwrap().push(message);
        std::future::ready(self.makes.clone())
    }
}

/// A question as the stand-in heard it. It has no `Debug`, since it holds what it was asked by.
struct Heard {
    /// Its first line.
    line: String,
    /// The bearer's token that it came with: a proof (of the app), or a forge token.
    bearer: String,
    /// Its other headers.
    headers: BTreeMap<String, String>,
    /// Its body.
    body: String,
}

/// Returns the one question that `server` heard since it was last asked.
fn the_one_heard(server: &mut TestServer) -> Heard {
    let questions = server.heard();
    assert_eq!(questions.len(), 1, "questions were heard");
    let (head, body) = questions[0].split_once("\r\n\r\n").unwrap();
    let mut lines = head.lines();
    let line = lines.next().unwrap().to_owned();
    let mut headers: BTreeMap<String, String> = lines
        .map(|header| header.split_once(": ").unwrap())
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    let bearer = headers.remove("authorization").unwrap();
    Heard {
        line,
        bearer: bearer.strip_prefix("Bearer ").unwrap().to_owned(),
        headers,
        body: body.to_owned(),
    }
}

/// Returns the time at which the tests ask, nine tenths of a second past 31 December 2026, 12:00 UTC.
fn now() -> Time {
    serde_json::from_value(json!("2026-12-31T12:00:00.9Z")).unwrap()
}

/// Returns when the tests' tokens end: 31 December 2026, 13:00 UTC.
fn ends() -> Time {
    serde_json::from_value(json!("2026-12-31T13:00:00Z")).unwrap()
}

/// Returns the time `seconds` after the tests' tokens were made, an hour before they end: 31 December 2026, 12:00 UTC.
fn since_made(seconds: u32) -> Time {
    ends().minus_seconds(60 * 60).plus_seconds(seconds)
}

/// Returns a made-up token's text of the form that GitHub gives today: some five hundred characters, with two full stops among them.
fn made_up() -> String {
    format!(
        "made-up-token-{}.{}.{}",
        "b".repeat(86),
        "c".repeat(200),
        "d".repeat(218)
    )
}

/// Returns the token whose text is `text`.
fn token(text: &str) -> ForgeToken {
    ForgeToken::read(text.to_owned(), ends()).unwrap()
}

/// Returns the rights of a token that writes, as law 30 of `docs/spec/landing.md` states them, by GitHub's names.
fn writing() -> Value {
    json!({
        "actions": "read",
        "checks": "read",
        "contents": "write",
        "metadata": "read",
        "pull_requests": "write",
        "statuses": "read",
    })
}

/// Returns the rights of a token that only reads, as law 30 states them, by GitHub's names.
fn reading() -> Value {
    json!({
        "checks": "read",
        "contents": "read",
        "metadata": "read",
        "pull_requests": "read",
        "statuses": "read",
    })
}

/// Returns the body of GitHub's answer that holds the token whose text is `text`, which opens the repositories of [`REPOSITORIES`] with `rights`.
fn body(text: &str, rights: &Value) -> Value {
    json!({
        "token": text,
        "expires_at": "2026-12-31T13:00:00Z",
        "permissions": rights,
        "repository_selection": "selected",
        "repositories": [
            {"id": 42, "name": "made-up", "private": true},
            {"id": 11, "name": "made-up-too", "private": false},
        ],
    })
}

/// Returns what a server answers with `status`, `headers`, each with its line's end, and `body`.
fn answers(status: &str, headers: &str, body: &str) -> Does {
    let length = body.len();
    let head = format!("HTTP/1.1 {status}\r\n{headers}content-length: {length}\r\n\r\n");
    Does::Answers(format!("{head}{body}").into_bytes())
}

/// Returns a stand-in for GitHub that does each of `does`, and the tokens that are asked of it, by an app whose key is `key`, or by none.
fn asked_of(does: Vec<Does>, key: Option<MadeUpKey>) -> (TestServer, GitHubTokens<MadeUpKey>) {
    let (server, outward) = TestServer::start(does, None).unwrap();
    let app = key.map(app);
    let tokens = GitHubTokens::new(outward, GITHUB, app);
    (server, tokens.ok().unwrap())
}

/// Returns the tests' app, whose key is `key`.
fn app(key: MadeUpKey) -> App<MadeUpKey> {
    App::new(AppClient::read(CLIENT).unwrap(), key)
}

/// Returns a key that signs.
fn key() -> MadeUpKey {
    MadeUpKey::making(Ok(SIGNATURE.to_vec()))
}

/// Mints a token of the installation 7 that opens the repositories of [`REPOSITORIES`] with `rights`, now.
async fn mint(
    tokens: &GitHubTokens<MadeUpKey>,
    rights: ForgeRights,
) -> Result<ForgeToken, Unminted> {
    let repositories = TokenRepositories::of(REPOSITORIES.map(RepositoryId::numbered)).unwrap();
    let installation = InstallationId::numbered(7);
    tokens
        .mint(installation, &repositories, rights, now())
        .await
}

/// Revokes the made-up token half an hour after it was made, when the forge has long known it.
async fn revoke(tokens: &GitHubTokens<MadeUpKey>) -> Result<(), Unrevoked> {
    tokens.revoke(&token(&made_up()), since_made(30 * 60)).await
}
