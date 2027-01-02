// SPDX-License-Identifier: Apache-2.0
//! What the tests of the endpoints call: a program that serves the organisation `local`, with that organisation's first token, a token that has ended, a pool's token, an automation's, a second organisation on the program's database, and a request over HTTP, written byte by byte, with its answer. A request that an endpoint reads, made from its row of the table, is in `table`, an attempt whose turn host calls, with its token, in `attempts`, and the time by which what an issuer signed is judged in `clock`.

pub(crate) mod attempts;
pub(crate) mod clock;
pub(crate) mod table;

use std::fs;
use std::io::{BufRead as _, BufReader, ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use access_application::{
    Bearer, Founders, Made, NewOrganisation, Store, Token, TokenType, make_organisation,
};
use access_domain::Email;
use access_ports::Found;
use access_ports::suite::{LONG_AGO, keep_automations_token, keep_persons_token, keep_pools_token};
use firstorder_http::testing::of_http_alone;
use pg::{Bound, TestDatabase};
use serde_json::{Value, json};
use wire::access::OrganisationId;
use wire::board::ActorId;
use wire::policy;

use crate::organisations::{files, made_with_token};
use crate::running::{Running, WAIT};
use crate::serve::{LOCAL, asked, front_of, local, started};

/// The schema of what `GET /v1/orgs/{org}/cards/{card}` answers, as the repository holds it.
pub(crate) const CARD_VIEW: &str = include_str!("../../../../../contracts/card-view.json");

/// The schema of what a command sent to an endpoint answers, as the repository holds it.
pub(crate) const COMMITTED: &str = include_str!("../../../../../contracts/committed.json");

/// A card's id, made by its caller.
pub(crate) const CARD: &str = "00000000-0000-4000-8000-000000000001";

/// Another card's id, made by its caller.
pub(crate) const OTHER: &str = "00000000-0000-4000-8000-000000000002";

/// The id of the second organisation, which [`beta`] makes.
pub(crate) const BETA: &str = "beta";

/// The fix of a path or a method that no endpoint holds: the address of each endpoint, every command on a card under one, and every command of a turn under another.
pub(crate) const ENDPOINTS: &str = "Send one of the endpoints: `GET /v1/caller`, `GET /v1/orgs/{org}/cards`, `POST /v1/orgs/{org}/cards`, `POST /v1/orgs/{org}/cards/{card}/{command}`, `GET /v1/orgs/{org}/cards/{card}`, `GET /v1/orgs/{org}/cards/{card}/why`, `GET /v1/orgs/{org}/asks`, `GET /v1/orgs/{org}/feed`, `GET /v1/orgs/{org}/settings`, `GET /v1/orgs/{org}/boards`, `GET /v1/orgs/{org}/boards/{board}`, `GET /v1/orgs/{org}/tags`, `GET /v1/orgs/{org}/tags/{tag}`, `GET /v1/orgs/{org}/repositories`, `GET /v1/orgs/{org}/repositories/{repository}`, `GET /v1/orgs/{org}/policy`, `GET /v1/orgs/{org}/state`, `GET /v1/orgs/{org}/tokens`, `DELETE /v1/orgs/{org}/tokens/{token}`, `PUT /v1/orgs/{org}/pools/{pool}`, `POST /v1/orgs/{org}/pools/{pool}/runner/register`, `POST /v1/orgs/{org}/pools/{pool}/runner/claim`, `POST /v1/orgs/{org}/pools/{pool}/runner/return`, `POST /v1/orgs/{org}/pools/{pool}/runner/retire`, `GET /v1/orgs/{org}/turns/{card}/{turn}/card`, `POST /v1/orgs/{org}/turns/{card}/{turn}/report`, `POST /v1/orgs/{org}/turns/{card}/{turn}/end`, `POST /v1/deliveries/{app}` and `POST /v1/orgs/{org}/turns/{card}/{turn}/commands/{command}`.";

/// A program that serves, with where it listens and a token to call it by.
pub(crate) struct Served {
    /// The program.
    pub(crate) running: Running,
    /// Where it listens.
    pub(crate) listen: SocketAddr,
    /// The first token of `local`, its first admin's.
    pub(crate) token: String,
}

/// Makes `local` on `test`, which is empty, with the files of the folder `policy` and a first token, as [`made_with_token`] does, and then serves on it, as [`serving`] does with `environment`. The files of the test `name` go to a folder of its own.
pub(crate) fn served(
    test: &TestDatabase,
    policy: &Path,
    name: &str,
    environment: &[(&str, &str)],
) -> Served {
    let token = made_with_token(test, policy, &place(name).join("credentials.toml"));
    let (running, listen) = serving(test, environment);
    Served {
        running,
        listen,
        token,
    }
}

/// Starts `serve` for its front on `test`, which is of the program's tables, on a port of the loopback that the system chooses, with `environment` besides, and returns it with the address that it says that it listens on, once it is ready.
pub(crate) fn serving(test: &TestDatabase, environment: &[(&str, &str)]) -> (Running, SocketAddr) {
    let mut command = front_of(test);
    command.envs(environment.iter().copied());
    let (running, listen) = started(&mut command);
    assert_eq!(asked(listen, "/readyz"), 200);
    (running, listen)
}

/// Keeps on `test`, which a program has brought to access's shape, a laptop's token of the organisation `local`, for the policy's reporter, `alan@example.com`, made on 1 January 2001, so that it has ended; returns its text, as a request shows it.
pub(crate) async fn ended_token(test: &TestDatabase) -> String {
    let at = local(test).fixed(LONG_AGO);
    kept_token_of(&at, LOCAL, "alan@example.com", &[7; 32]).await
}

/// Returns the text of a laptop's token of the organisation `org` that no test keeps: its checksum is right, so that only a store tells it from one that is kept.
pub(crate) fn made_up(org: &str) -> String {
    made_up_of(TokenType::Laptop, org)
}

/// Returns the text of a token of the type `kind` that no test keeps, as [`made_up`] does a laptop's.
pub(crate) fn made_up_of(kind: TokenType, org: &str) -> String {
    Token::made(kind, &org.parse().unwrap(), &[8; 32])
        .written()
        .to_owned()
}

/// Makes the organisation `beta` on `test`, which is of the program's tables, beside any that it holds: Grace is named first in it, the files of the folder `policy` are its policy, and she holds a live laptop's token of it, whose text it returns, as a request shows it.
pub(crate) async fn beta(test: &TestDatabase, policy: &Path) -> String {
    let bound = access_infrastructure::bound(test.database().clone(), &BETA.parse().unwrap());
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let grace = policy::Email::from_str("grace@example.com").unwrap();
    let unit = access_infrastructure::begin(test.database()).await.unwrap();
    let made = make_organisation(
        &access,
        unit,
        &NewOrganisation::new(&grace),
        Founders {
            platform: ActorId::numbered(0xb0),
            first: ActorId::numbered(0xb1),
            build: ActorId::numbered(0xb2),
            investigate: ActorId::numbered(0xb3),
        },
    )
    .await
    .unwrap();
    let (unit, _) = match made {
        Made::New(made) => made,
        Made::Kept | Made::Removed => panic!("the organisation `beta` was there already"),
    };
    unit.finish().await.unwrap();
    let board = board_infrastructure::PostgresStore::new(bound.clone());
    board_application::keep_policy_files(&board, &files(policy))
        .await
        .unwrap();
    kept_token(&bound, BETA, "grace@example.com").await
}

/// Keeps a laptop's token of the organisation `org`, to which `bound` is bound, for the person of `address`, made at the time of the unit that `bound` begins; returns its text, as a request shows it.
pub(crate) async fn kept_token(bound: &Bound, org: &str, address: &str) -> String {
    kept_token_of(bound, org, address, &[9; 32]).await
}

/// Keeps a laptop's token as [`kept_token`] does, made of `bytes`, so that a test keeps two that differ.
pub(crate) async fn kept_token_of(
    bound: &Bound,
    org: &str,
    address: &str,
    bytes: &[u8; 32],
) -> String {
    let organisation: OrganisationId = org.parse().unwrap();
    let store = access_infrastructure::PostgresStore::new(bound.clone());
    let address = Email::read(&policy::Email::from_str(address).unwrap());
    let token = Token::made(TokenType::Laptop, &organisation, bytes);
    let unit = bound.begin().await.unwrap();
    let id = ActorId::from_str("00000000-0000-4000-8000-0000000000a1").unwrap();
    let kept = keep_persons_token(&store, unit, &address, id, &token).await;
    kept.unwrap().finish().await.unwrap();
    token.written().to_owned()
}

/// Keeps for the pool `pool` of the organisation `org`, to which `bound` is bound, a token whose random bytes are each `byte`, made at the time of the unit that `bound` begins, and returns it.
pub(crate) async fn kept_for_a_pool(bound: &Bound, org: &str, pool: &str, byte: u8) -> Token {
    let store = access_infrastructure::PostgresStore::new(bound.clone());
    let token = Token::made(TokenType::Pool, &org.parse().unwrap(), &[byte; 32]);
    let unit = bound.begin().await.unwrap();
    let kept = keep_pools_token(&store, unit, &pool.parse().unwrap(), &token).await;
    kept.unwrap().finish().await.unwrap();
    token
}

/// Keeps on `test`, which a program has brought to access's shape, a live token of the organisation `local` for its pool `main`, of which nothing else is kept, and holds that access finds it live and that pool's; returns its text, as a request shows it.
pub(crate) async fn pools_token(test: &TestDatabase) -> String {
    let bound = local(test);
    let token = kept_for_a_pool(&bound, LOCAL, "main", 10).await;
    let store = access_infrastructure::PostgresStore::new(bound);
    let found = store.token(&token.hash()).await.unwrap();
    assert_eq!(found, Found::Live(Bearer::Pool("main".parse().unwrap())));
    token.written().to_owned()
}

/// Keeps in each organisation that `test` holds, where it has none yet, an automation of the actor 167, by hand, so that each holds the same one, where `automation create` would draw another; and then, for the one of the organisation `org`, a live token whose random bytes are each `byte`, whose text it returns, as a request shows it.
pub(crate) async fn automations_token(test: &TestDatabase, org: &str, byte: u8) -> String {
    test.kept(
        "INSERT INTO actors (org, id, kind)
        SELECT id, '00000000-0000-0000-0000-0000000000a7'::uuid, 'automation' FROM organisations
        ON CONFLICT DO NOTHING",
    )
    .await
    .unwrap();
    let organisation: OrganisationId = org.parse().unwrap();
    let bound = access_infrastructure::bound(test.database().clone(), &organisation);
    let store = access_infrastructure::PostgresStore::new(bound.clone());
    let token = Token::made(TokenType::Automation, &organisation, &[byte; 32]);
    let unit = bound.begin().await.unwrap();
    let kept = keep_automations_token(&store, unit, ActorId::numbered(0xa7), &token).await;
    kept.unwrap().finish().await.unwrap();
    token.written().to_owned()
}

/// Returns an empty folder of its own for the files of the test `name`.
pub(crate) fn place(name: &str) -> PathBuf {
    let place = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("firstorder-endpoints")
        .join(name);
    if place.exists() {
        fs::remove_dir_all(&place).unwrap();
    }
    fs::create_dir_all(&place).unwrap();
    place
}

/// Reads the boards of the organisation that `org` gives in the address, by `token`, at what `rest` adds to the address of their list, a board or a query, and returns what it answers.
pub(crate) fn boards_of(org: &str, listen: SocketAddr, token: &str, rest: &str) -> (u16, Value) {
    let path = format!("/v1/orgs/{org}/boards{rest}");
    http(listen, "GET", &path, &pairs(&by(token, None)), "")
}

/// Reads the tags of the organisation that `org` gives in the address, by `token`, at what `rest` adds to the address of their list, a tag or a query, and returns what it answers.
pub(crate) fn tags_of(org: &str, listen: SocketAddr, token: &str, rest: &str) -> (u16, Value) {
    let path = format!("/v1/orgs/{org}/tags{rest}");
    http(listen, "GET", &path, &pairs(&by(token, None)), "")
}

/// Reads the repositories of the organisation that `org` gives in the address, by `token`, at what `rest` adds to the address of their list, a repository or a query, and returns what it answers.
pub(crate) fn repositories_of(
    org: &str,
    listen: SocketAddr,
    token: &str,
    rest: &str,
) -> (u16, Value) {
    let path = format!("/v1/orgs/{org}/repositories{rest}");
    http(listen, "GET", &path, &pairs(&by(token, None)), "")
}

/// Reads the settings of the organisation that `org` gives in the address, by `token`, and returns what it answers.
pub(crate) fn settings_of(org: &str, listen: SocketAddr, token: &str) -> (u16, Value) {
    http(
        listen,
        "GET",
        &format!("/v1/orgs/{org}/settings"),
        &pairs(&by(token, None)),
        "",
    )
}

/// Reads the whole policy of the organisation that `org` gives in the address, by `token`, and returns what it answers.
pub(crate) fn policy_of(org: &str, listen: SocketAddr, token: &str) -> (u16, Value) {
    let path = format!("/v1/orgs/{org}/policy");
    http(listen, "GET", &path, &pairs(&by(token, None)), "")
}

/// Reads the page of the feed that `query` asks for, written with its `?`, of the organisation that `org` gives in the address, by `token`, and returns what it answers.
pub(crate) fn feed_of(org: &str, listen: SocketAddr, token: &str, query: &str) -> (u16, Value) {
    http(
        listen,
        "GET",
        &format!("/v1/orgs/{org}/feed{query}"),
        &pairs(&by(token, None)),
        "",
    )
}

/// Sends `method` to `path` at `listen` with `headers` and `body`, and returns the status and the JSON that it answers, as [`answer_text`] does its whole text.
pub(crate) fn http(
    listen: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> (u16, Value) {
    parsed(&answer_text(listen, method, path, headers, body))
}

/// Sends `method` to `path` at `listen` with `headers` and `body`, and returns the whole text that it answers, its head too, but for the line of its head that says when it was sent. Its write and its read are each bounded by [`WAIT`].
pub(crate) fn answer_text(
    listen: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> String {
    let mut stream = TcpStream::connect(listen).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    stream.set_write_timeout(Some(WAIT)).unwrap();
    let asked = request(method, path, headers, body);
    stream.write_all(asked.as_bytes()).unwrap();
    let mut text = String::new();
    stream.read_to_string(&mut text).unwrap();
    undated(&text)
}

/// Returns the answer `text` but for the line of its head that says when it was sent.
fn undated(text: &str) -> String {
    text.split_inclusive("\r\n")
        .filter(|line| !line.starts_with("date: "))
        .collect()
}

/// Returns the text of a request of `method` to `path`, with `headers`, and `body` of a stated length.
pub(crate) fn request(method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> String {
    format!(
        "{method} {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{}\r\n{body}",
        body.len(),
        in_a_head(headers)
    )
}

/// Returns `headers` as the lines of a request's head.
fn in_a_head(headers: &[(&str, &str)]) -> String {
    headers
        .iter()
        .fold(String::new(), |written, (name, value)| {
            written + name + ": " + value + "\r\n"
        })
}

/// How a request says how long its body is.
#[derive(Clone, Copy)]
pub(crate) enum Length {
    /// In its head, before the body.
    Stated,
    /// By the body's chunks alone, so that nothing says it before the last.
    InChunks,
}

/// What a program sends first where it asks for a body that waits to be asked for.
pub(crate) const ASKED_FOR: &str = "HTTP/1.1 100 Continue\r\n\r\n";

/// A request whose head was sent, and whose body waits for the program to ask for it.
pub(crate) struct Headed {
    /// Where the body goes.
    stream: TcpStream,
    /// What the program answers after its first line.
    answer: BufReader<TcpStream>,
    /// The first line that it answered: the first of [`ASKED_FOR`], where it asked for the body.
    opening: String,
}

impl Headed {
    /// Sends the head of a request of `method` to `path` at `listen` with `headers` and `length`, the header that says how long its body is, and that the body waits to be asked for; and reads the first line that the program answers, so that it has asked for the body, or refused the request, once this returns.
    pub(crate) fn sent(
        listen: SocketAddr,
        (method, path): (&str, &str),
        headers: &[(&str, &str)],
        length: &str,
    ) -> Self {
        let mut stream = TcpStream::connect(listen).unwrap();
        stream.set_read_timeout(Some(WAIT)).unwrap();
        stream.set_write_timeout(Some(WAIT)).unwrap();
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nExpect: 100-continue\r\nContent-Type: application/json\r\n{length}\r\n{}\r\n",
            in_a_head(headers)
        )
        .unwrap();
        let mut answer = BufReader::new(stream.try_clone().unwrap());
        let mut opening = String::new();
        answer.read_line(&mut opening).unwrap();
        Self {
            stream,
            answer,
            opening,
        }
    }

    /// Sends `body`, as its length was said, where the program asked for it, and returns the whole text that the program answered, as [`answer_text`] does, which opens with [`ASKED_FOR`] where it did.
    ///
    /// A program may answer, and close, before it read all of a body that it asked for. So a write that then fails is passed by, and the answer is read as [`until_closed`] says.
    pub(crate) fn answered(mut self, body: &str) -> String {
        if ASKED_FOR.strip_suffix("\r\n") == Some(self.opening.as_str()) {
            let _ = self.stream.write_all(body.as_bytes());
        }
        undated(&(self.opening + &until_closed(&mut self.answer)))
    }
}

/// Sends `method` to `path` at `listen` with `headers`, and `body`, whose length is said as `length` says, once the program asks for it alone; and returns the whole text that it answers, as [`Headed::answered`] does. So an answer that came before any of the body was read is told from one that came after.
pub(crate) fn answer_once_asked(
    listen: SocketAddr,
    asked: (&str, &str),
    headers: &[(&str, &str)],
    (length, body): (Length, &str),
) -> String {
    let (says, sent) = match length {
        Length::Stated => (format!("Content-Length: {}", body.len()), body.to_owned()),
        Length::InChunks => (
            "Transfer-Encoding: chunked".to_owned(),
            format!("{:x}\r\n{body}\r\n0\r\n\r\n", body.len()),
        ),
    };
    Headed::sent(listen, asked, headers, &says).answered(&sent)
}

/// Reads the whole answer on `stream`: its status and its JSON.
pub(crate) fn answer(stream: &mut TcpStream) -> (u16, Value) {
    let mut text = String::new();
    stream.read_to_string(&mut text).unwrap();
    parsed(&text)
}

/// Reads the whole answer on `stream` of a server that answered before it read all that was sent, and closed, as [`until_closed`] says: its status and its JSON.
pub(crate) fn answer_unread(stream: &mut TcpStream) -> (u16, Value) {
    parsed(&until_closed(stream))
}

/// Reads the text on `stream` up to the connection's end or its reset, whichever comes.
///
/// A socket closed with bytes that it never read ends in a reset, not an end, and the reset may come before or after the test reads the answer that went ahead of it: so a reset ends the reading as an end does, and the answer must still be whole, its JSON read to its last byte, which whoever parses the text finds.
fn until_closed(stream: &mut impl Read) -> String {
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
    String::from_utf8(bytes).unwrap()
}

/// Returns the status and the JSON of the answer `text`, which must be whole: of an answer that is lines, the list of them, each ended by a line feed. The fix of a refusal is held to be true at both doors, so that each refusal that a test meets is.
pub(crate) fn parsed(text: &str) -> (u16, Value) {
    let status = text.split(' ').nth(1).unwrap().parse().unwrap();
    let (head, body) = text.split_once("\r\n\r\n").unwrap();
    if !head.contains("content-type: application/x-ndjson") {
        let answer = serde_json::from_str(body).unwrap();
        assert_eq!(of_http_alone(&answer), None, "{answer}");
        return (status, answer);
    }
    let lines = body.strip_suffix('\n').unwrap().split('\n');
    let lines = lines.map(|line| serde_json::from_str::<Value>(line).unwrap());
    (status, lines.collect())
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

/// Returns the path of the cards of the organisation that `org` gives in the address, whatever text it is.
pub(crate) fn cards_of(org: &str) -> String {
    format!("/v1/orgs/{org}/cards")
}

/// Creates in `local` the card `id` on the board `board`, titled `title`, by `token` under the key `key`, and returns what it answers.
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
        &cards_of(LOCAL),
        &pairs(&by(token, Some(key))),
        &body,
    )
}

/// Reads the card of `local` that `card` names by `token`, and returns what it answers.
pub(crate) fn read(listen: SocketAddr, token: &str, card: &str) -> (u16, Value) {
    read_in(LOCAL, listen, token, card)
}

/// Asks why the card of `local` waits that `card` names, by `token`, and returns what it answers.
pub(crate) fn why(listen: SocketAddr, token: &str, card: &str) -> (u16, Value) {
    let path = format!("{}/{card}/why", cards_of(LOCAL));
    http(listen, "GET", &path, &pairs(&by(token, None)), "")
}

/// Reads the card that `card` names, of the organisation that `org` gives in the address, by `token`, and returns what it answers.
pub(crate) fn read_in(org: &str, listen: SocketAddr, token: &str, card: &str) -> (u16, Value) {
    http(
        listen,
        "GET",
        &format!("{}/{card}", cards_of(org)),
        &pairs(&by(token, None)),
        "",
    )
}
