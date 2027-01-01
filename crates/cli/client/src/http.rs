// SPDX-License-Identifier: Apache-2.0
//! The transport over HTTP: each call made once to the endpoint that it names, of the organisation that the caller's token names, or to the address of the server's readiness, with that token and the command's key in their headers, a command and the read of a card under the token of a turn's attempt to that turn's own endpoints, and in its query the revision that a command expects, where a page of the feed or of the list of asks begins and of which card it is, what narrows a list of cards and which page of it is read, or which page of the repositories or of the tokens is, as `wire::endpoints` publishes them.

use std::sync::OnceLock;
use std::time::Duration;

use serde_json::{Map, Value};
use ureq::Agent;
use ureq::tls::TlsConfig;
use wire::board::{CardFilter, CardId, CommandKey, Seq};
use wire::endpoints::{
    AFTER, ASKS_AT, Address, CALLER_AT, CARD_AT, CARDS_AT, CLAIM_AT, COMMAND_AT, CREATE_AT, END_AT,
    EXPECT, FEED_AT, KEY, LONGEST_ANSWER, Method, OF_BOARD, OF_CARD, OF_HOLDER, OF_OWNER, OF_ROLE,
    OF_TAG, OF_TYPE, PAGE_LIMIT, POLICY_AT, REGISTER_AT, REPORT_AT, REPOSITORIES_AT, REPOSITORY_AT,
    RETIRE_AT, RETURN_AT, TOKEN, TOKEN_AT, TOKENS_AT, TURN_CARD_AT, TURN_COMMAND_AT, WHY_AT,
    written_holder,
};
use wire::flow::{AttemptRef, TurnNumber};
use wire::object::Id;
use wire::{Code, Readiness, Refusal};

use crate::call::{Call, LATE, NO_CONNECTION, Response, Stop, Transport};
use crate::credentials::{Server, addressed, asked_for};
use crate::lookup::Lookup;
use crate::source::Source;
use crate::tls::{self, Believing, Roots, Unbelieved};

/// The statuses under 500 of an answer that is no envelope by which a gateway asks for the same call later: 408, that it had waited too long, and 429, that it was called too often.
const LATER: [u16; 2] = [408, 429];

/// The longest that one call of the program may take, from opening its connection to the last byte of its answer: the bound that the program gives [`Http`] for each command that calls the server. Past it, nothing answered. A pool's runner has a longer one of its own, since a `claim` may wait at the server for as long as this.
pub const CALL: Duration = Duration::from_secs(30);

/// The transport over HTTP, to the server that was found, or carrying why none was.
pub struct Http {
    /// The server and the token, or why none was found.
    server: Result<Server, Box<Stop>>,
    /// The client of plain HTTP, which is handed no address of TLS.
    plain: Agent,
    /// The authorities whose word on the certificate of a server of TLS is taken.
    roots: Roots,
    /// The client of HTTP over TLS, made at the first call that needs it, or why it could not be: the authorities are read then, and never again.
    over_tls: OnceLock<Result<Agent, Box<Stop>>>,
}

impl Http {
    /// Returns the transport to `server`, each of whose calls takes `bound` at most, from opening its connection, with the handshake of TLS where there is one, to the last byte of its answer; or the one that refuses each call as `server` says, where no server was found. The program gives it [`CALL`] for each command that calls the server, and a pool's runner a longer one. A server of TLS is believed by the authorities that the machine trusts.
    #[must_use]
    pub fn new(server: Result<Server, Box<Stop>>, bound: Duration) -> Self {
        Self::by(server, bound, Roots::Machine)
    }

    /// Returns the transport that [`new`](Self::new) does, which believes a server of TLS by one authority alone, that of a test's own, whose certificate is `root`, as DER.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn believing(server: Result<Server, Box<Stop>>, bound: Duration, root: &[u8]) -> Self {
        Self::by(server, bound, Roots::One(root.to_vec()))
    }

    /// Returns the transport to `server`, as [`new`](Self::new) does, which believes a server of TLS by `roots`.
    fn by(server: Result<Server, Box<Stop>>, bound: Duration, roots: Roots) -> Self {
        Self {
            server,
            plain: agent(Some(bound), None),
            roots,
            over_tls: OnceLock::new(),
        }
    }

    /// Returns the longest that each of its calls may take, as the library of HTTP holds it.
    #[must_use]
    pub fn bound(&self) -> Option<Duration> {
        self.plain.config().timeouts().global
    }

    /// Returns the client of HTTP that calls `server`: over TLS where its address is one of TLS, and else plain.
    fn agent(&self, server: &Server) -> Result<&Agent, Box<Stop>> {
        if !server.over_tls() {
            return Ok(&self.plain);
        }
        let made = self.over_tls.get_or_init(|| {
            tls::settings(&self.roots).map(|settings| agent(self.bound(), Some(settings)))
        });
        made.as_ref().map_err(Clone::clone)
    }
}

/// Returns the client of HTTP each of whose calls takes `bound` at most, over TLS as `settings` says where they are given: it follows no answer elsewhere, takes no proxy from the environment, takes any status as an answer and never tries twice.
fn agent(bound: Option<Duration>, settings: Option<TlsConfig>) -> Agent {
    let mut config = Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .proxy(None)
        .timeout_global(bound);
    if let Some(settings) = settings {
        config = config.tls_config(settings);
    }
    Agent::with_parts(config.build(), Believing::default(), Lookup::default())
}

impl Transport for Http {
    fn call(&self, call: &Call<'_>) -> Result<Response, Box<Stop>> {
        let server = self.server.as_ref().map_err(Clone::clone)?;
        let (method, path, key, body) = sent(server, call)?;
        let url = format!("{}{path}", server.url());
        let token = format!("Bearer {}", server.token());
        let agent = self.agent(server)?;
        let answered = match method {
            Method::Post => {
                let mut request = agent
                    .post(&url)
                    .header("content-type", "application/json")
                    .header(TOKEN, &token);
                if let Some(key) = key {
                    request = request.header(KEY, key.as_str());
                }
                request.send(&body[..])
            }
            Method::Get => agent.get(&url).header(TOKEN, &token).call(),
            // No call of this client writes an object yet.
            Method::Put => agent
                .put(&url)
                .header("content-type", "application/json")
                .header(TOKEN, &token)
                .send(&body[..]),
            Method::Delete => agent.delete(&url).header(TOKEN, &token).call(),
        };
        let bound = self.bound().unwrap_or_default();
        let response = answered.map_err(|error| Box::new(unheard(&error, call, server, bound)))?;
        let status = response.status().as_u16();
        let mut body = response.into_body();
        let body = match body.with_config().limit(LONGEST_ANSWER).read_to_vec() {
            Ok(body) => body,
            Err(ureq::Error::BodyExceedsLimit(_)) => {
                return Err(Box::new(unread(status, call, server)));
            }
            Err(error) => return Err(Box::new(unanswered(&error, call, server, bound))),
        };
        Ok(Response {
            status,
            body,
            unread: unread(status, call, server),
        })
    }

    fn server(&self) -> Result<&Server, Box<Stop>> {
        self.server.as_ref().map_err(Clone::clone)
    }

    fn attempt(&self) -> Option<AttemptRef> {
        self.server.as_ref().ok()?.attempt()
    }
}

/// What a call sends: its method; its path, with its query after it; its key, where it is a command's; and its body, empty where it has none.
type Sent<'a> = (Method, String, Option<&'a CommandKey>, Vec<u8>);

/// Returns what `call` sends to `server`, its path with its `{org}` filled in as [`of`] does.
fn sent<'a>(server: &Server, call: &Call<'a>) -> Result<Sent<'a>, Box<Stop>> {
    Ok(match *call {
        Call::Create { create, key } => {
            let (method, path) = of_a_command(server, None, "create");
            (method, path, Some(key), json(create)?)
        }
        Call::Send {
            card,
            command,
            key,
            expect,
        } => {
            let (name, args) = named(command)?;
            let expect = query([(EXPECT, expect.map(|expect| expect.to_string()))]);
            let (method, path) = of_a_command(server, Some(card), &name);
            (method, format!("{path}{expect}"), Some(key), args)
        }
        Call::Read { card } => of_a_view(server, card),
        Call::Why { card } => of_a_card(server, WHY_AT, card),
        Call::List {
            filter,
            after,
            limit,
        } => of_a_list(server, CARDS_AT, &narrowed(filter, after, limit)),
        Call::Asks { card, after, limit } => {
            of_a_list(server, ASKS_AT, &asked(after, card, Some(limit)))
        }
        Call::Feed { after, card } => of_a_list(server, FEED_AT, &asked(after, card, None)),
        Call::Policy => (POLICY_AT.method, of(server, POLICY_AT), None, Vec::new()),
        Call::Ready => (Method::Get, Readiness::PATH.to_owned(), None, Vec::new()),
        Call::Caller => (CALLER_AT.method, of(server, CALLER_AT), None, Vec::new()),
        Call::Repositories { after, limit } => {
            let after = after.map(|after| after.as_str().to_owned());
            of_a_list(server, REPOSITORIES_AT, &paged(after, limit))
        }
        Call::Repository { repository } => {
            let repository = segment(repository.as_str());
            let path = of(server, REPOSITORY_AT).replace("{repository}", &repository);
            (REPOSITORY_AT.method, path, None, Vec::new())
        }
        Call::Tokens { after, limit } => {
            let after = after.map(|after| after.to_string());
            of_a_list(server, TOKENS_AT, &paged(after, limit))
        }
        Call::EndToken { token } => {
            let path = of(server, TOKEN_AT).replace("{token}", &segment(&token.to_string()));
            (TOKEN_AT.method, path, None, Vec::new())
        }
        Call::Register { pool, call } => of_a_pool(server, REGISTER_AT, pool, json(call)?),
        Call::Claim { pool, call } => of_a_pool(server, CLAIM_AT, pool, json(call)?),
        Call::Return { pool, call } => of_a_pool(server, RETURN_AT, pool, json(call)?),
        Call::Retire { pool, call } => of_a_pool(server, RETIRE_AT, pool, json(call)?),
        Call::Report { card, turn, call } => {
            of_a_turn(server, REPORT_AT, (&card.to_string(), turn), json(call)?)
        }
        Call::End { card, turn, call } => {
            of_a_turn(server, END_AT, (&card.to_string(), turn), json(call)?)
        }
    })
}

/// Returns the path of `address`, one of `wire::endpoints`, with its `{org}` filled in: the organisation that `server`'s token names, so that no call asks one organisation with another's token.
fn of(server: &Server, address: Address) -> String {
    address
        .path
        .replace("{org}", &segment(server.organisation().as_str()))
}

/// Returns the method and the path of the command `name` on `card`, or, where it names none, of a create, with its `{org}` filled in as [`of`] does. Under the token of a turn's attempt it is that turn's own endpoint, which takes a create at the turn's card; and `card` stands there as the caller names it, so that the server refuses a turn that names another. Under any other token it is the card's, and a create's its own.
fn of_a_command(server: &Server, card: Option<&str>, name: &str) -> (Method, String) {
    let filled = |address: Address, card: &str| {
        of(server, address)
            .replace("{card}", &segment(card))
            .replace("{command}", &segment(name))
    };
    match (server.attempt(), card) {
        (Some(own), card) => {
            let card = card.map_or_else(|| own.card.to_string(), ToOwned::to_owned);
            let path = filled(TURN_COMMAND_AT, &card);
            let turn = segment(&own.turn.to_string());
            (TURN_COMMAND_AT.method, path.replace("{turn}", &turn))
        }
        (None, Some(card)) => (COMMAND_AT.method, filled(COMMAND_AT, card)),
        (None, None) => (CREATE_AT.method, of(server, CREATE_AT)),
    }
}

/// Returns what the read of the card that `card` names sends: under the token of a turn's attempt, to what that turn is told of its own card, where `card` stands as the caller names it, so that the server refuses a turn that names another; and under any other token, to the card's view.
fn of_a_view(server: &Server, card: &str) -> Sent<'static> {
    match server.attempt() {
        Some(own) => of_a_turn(server, TURN_CARD_AT, (card, own.turn), Vec::new()),
        None => of_a_card(server, CARD_AT, card),
    }
}

/// Returns what a read of one card sends, at `address`, that of its view or of why it waits: its method; its path, with its `{org}` filled in as [`of`] does, and its `{card}` with `card`; and no key and no body, since a read has neither.
fn of_a_card(
    server: &Server,
    address: Address,
    card: &str,
) -> (Method, String, Option<&'static CommandKey>, Vec<u8>) {
    let path = of(server, address).replace("{card}", &segment(card));
    (address.method, path, None, Vec::new())
}

/// Returns what a call of a pool sends, at `address`, that of one of the four: its method; its path, with its `{org}` filled in as [`of`] does, and its `{pool}` with `pool`; no key, since such a call has none; and `body`, what it says.
fn of_a_pool(server: &Server, address: Address, pool: &Id, body: Vec<u8>) -> Sent<'static> {
    let path = of(server, address).replace("{pool}", &segment(pool.as_str()));
    (address.method, path, None, body)
}

/// Returns what a call of a turn sends, at `address`, that of its `report`, of its `end` or of what it is told of its card: its method; its path, with its `{org}` filled in as [`of`] does, and its `{card}` and `{turn}` with `card` and `turn`; no key, since such a call has none; and `body`, what it says, nothing for a read.
fn of_a_turn(
    server: &Server,
    address: Address,
    (card, turn): (&str, TurnNumber),
    body: Vec<u8>,
) -> Sent<'static> {
    let path = of(server, address)
        .replace("{card}", &segment(card))
        .replace("{turn}", &segment(&turn.to_string()));
    (address.method, path, None, body)
}

/// Returns what a read of a page sends, at `address`, that of the feed or of a list: its method; its path, with its `{org}` filled in as [`of`] does, and then `query`; and no key and no body, since a read has neither.
fn of_a_list(server: &Server, address: Address, query: &str) -> Sent<'static> {
    let path = format!("{}{query}", of(server, address));
    (address.method, path, None, Vec::new())
}

/// Returns the query that holds each of `named`, a name and its value, that is given one, in their order, with its `?`; nothing where none is. The one writer of a query: each value is written as [`segment`] writes one, so that a space, a plus or a percent sign in it is read back as itself, whatever the value is.
fn query(named: impl IntoIterator<Item = (&'static str, Option<String>)>) -> String {
    let given: Vec<String> = named
        .into_iter()
        .filter_map(|(name, value)| Some(format!("{name}={}", segment(&value?))))
        .collect();
    if given.is_empty() {
        return String::new();
    }
    format!("?{}", given.join("&"))
}

/// Returns the query of a read of the feed that begins after the line `after`, of the lines of `card`; or, with `limit`, of one of the list of asks, whose page begins after the ask that the line `after` put, of those of `card`, and holds `limit` of them at the most.
fn asked(after: Option<Seq>, card: Option<CardId>, limit: Option<usize>) -> String {
    query([
        (AFTER, after.map(|after| after.get().to_string())),
        (OF_CARD, card.map(|card| card.to_string())),
        (PAGE_LIMIT, limit.map(|limit| limit.to_string())),
    ])
}

/// Returns the query of a read of a list in the order of its ids, whose page begins after the one whose id is `after` and holds `limit` of them at the most.
fn paged(after: Option<String>, limit: usize) -> String {
    query([(AFTER, after), (PAGE_LIMIT, Some(limit.to_string()))])
}

/// Returns the query of a read of the list of cards that `filter` narrows, whose page begins after the card that the line `after` created and holds `limit` cards at the most.
fn narrowed(filter: &CardFilter, after: Option<Seq>, limit: usize) -> String {
    let CardFilter {
        board,
        role,
        owner,
        holder,
        tag,
        r#type,
    } = filter;
    query([
        (OF_BOARD, board.as_ref().map(ToString::to_string)),
        (OF_ROLE, role.map(|role| role.name().to_owned())),
        (OF_OWNER, owner.as_ref().map(ToString::to_string)),
        (OF_HOLDER, holder.map(written_holder)),
        (OF_TAG, tag.as_ref().map(ToString::to_string)),
        (OF_TYPE, r#type.as_ref().map(ToString::to_string)),
        (AFTER, after.map(|after| after.get().to_string())),
        (PAGE_LIMIT, Some(limit.to_string())),
    ])
}

/// Returns `value` written as JSON.
fn json(value: &impl serde::Serialize) -> Result<Vec<u8>, Box<Stop>> {
    serde_json::to_vec(value).map_err(|error| Box::new(Stop::bug(&error.to_string())))
}

/// Returns the name of `command` and its arguments written as JSON, as its endpoint takes them.
fn named(command: &wire::board::Command) -> Result<(String, Vec<u8>), Box<Stop>> {
    let written =
        serde_json::to_value(command).map_err(|error| Box::new(Stop::bug(&error.to_string())))?;
    let mut written: Map<String, Value> = match written {
        Value::Object(written) => written,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            return Err(Box::new(Stop::bug("A command is written as no object.")));
        }
    };
    let name = match written.remove("command") {
        Some(Value::String(name)) => name,
        Some(
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::Array(_) | Value::Object(_),
        )
        | None => return Err(Box::new(Stop::bug("A command is written with no name."))),
    };
    let args = written.remove("args").unwrap_or(Value::Object(Map::new()));
    Ok((name, json(&args)?))
}

/// Returns `text` as one segment of a path, or as one value of a query: each byte but a letter, a digit, `-`, `.`, `_` and `~` written as `%` and its two hex digits.
fn segment(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// Returns what to do about an answer at `server`'s address that is not the server's: name the server's address, in the words of the place that it came from.
fn serving(server: &Server) -> String {
    match server.source() {
        Source::Variables | Source::File(_) => addressed(&server.whence()),
        Source::Given(place) => asked_for(place),
    }
}

/// Returns what the client says of `call` to `server`, which was given `bound`, where no answer began, as `error` says: `usage` where what answered over TLS was not believed to be the server, as [`Unbelieved`] says, or took no call without a certificate of the caller's own; and else what [`unanswered`] says, `away` for a connection that broke once the handshake was done, since a server that was believed may have heard the call. An answer that began came from one that was believed.
fn unheard(error: &ureq::Error, call: &Call<'_>, server: &Server, bound: Duration) -> Stop {
    if let Some(why) = Unbelieved::told(error) {
        return why.stop(server.url(), &server.whence());
    }
    if tls::asks_for_ours(error) {
        return tls::uncertified(server.url(), &server.whence());
    }
    unanswered(error, call, server, bound)
}

/// Returns what the client says of `call` to `server`, which was given `bound`, where the library of HTTP gave no answer, as `error` says: `away` alone where another try may mend it, as no connection, [`NO_CONNECTION`], no answer in time, [`LATE`], which it says in the bound's seconds, or a connection that ended, with what [`Call::again`] says; `usage` where something answered that does not speak HTTP as the server does, an address that does not read, or a request that HTTP cannot carry, as a card's name too long for any address; and `bug` for what this transport's own settings rule out, and for what the library may add later, in the library's words.
fn unanswered(error: &ureq::Error, call: &Call<'_>, server: &Server, bound: Duration) -> Stop {
    let away = |how: &str, reason: Option<&str>| {
        let says = format!("The server at `{}` did not answer{how}.", server.url());
        let refusal = Refusal::new(Code::Away, &says);
        let refusal = match reason {
            Some(reason) => refusal.with_reason(reason),
            None => refusal,
        };
        Stop::of(refusal, &call.again())
    };
    let why = format!(": {error}");
    match error {
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => {
            away(&why, Some(NO_CONNECTION))
        }
        ureq::Error::Io(broken) => away(&why, untaken(broken.kind()).then_some(NO_CONNECTION)),
        ureq::Error::Timeout(_) => {
            let within = format!(" in {} seconds", bound.as_secs_f64());
            away(&within, Some(LATE))
        }
        ureq::Error::BadUri(_) => Stop::new(
            Code::Usage,
            &format!(
                "The address that {} holds, `{}`, does not read as one.",
                server.whence(),
                server.url()
            ),
            &serving(server),
        ),
        ureq::Error::Protocol(_) | ureq::Error::LargeResponseHeader(_, _) => Stop::new(
            Code::Usage,
            &format!(
                "What answered at `{}`, the address that {} holds, does not answer as the server does: {error}.",
                server.url(),
                server.whence()
            ),
            &serving(server),
        ),
        ureq::Error::Http(_) => Stop::new(
            Code::Usage,
            &format!(
                "The call names what no request of HTTP can carry, so nothing was sent: {error}."
            ),
            "Name the card by its id or its key, as its card view gives them, or the pool by its id, and give the token as it was written.",
        ),
        ureq::Error::StatusCode(_)
        | ureq::Error::RedirectFailed
        | ureq::Error::InvalidProxyUrl
        | ureq::Error::BodyExceedsLimit(_)
        | ureq::Error::TooManyRedirects
        | ureq::Error::Tls(_)
        | ureq::Error::Pem(_)
        | ureq::Error::Rustls(_)
        | ureq::Error::RequireHttpsOnly(_)
        | ureq::Error::ConnectProxyFailed(_)
        | ureq::Error::TlsRequired
        | ureq::Error::Other(_)
        | ureq::Error::BodyStalled => Stop::bug(&format!("The call could not be made: {error}.")),
        // What the library adds later, and this match does not name yet.
        _ => Stop::bug(&format!(
            "The library of HTTP failed the call in a way that this program does not know: {error}."
        )),
    }
}

/// Returns whether `broken` says that no connection was made, so that nothing took the call; any other may be of one that was.
const fn untaken(broken: std::io::ErrorKind) -> bool {
    matches!(
        broken,
        std::io::ErrorKind::ConnectionRefused
            | std::io::ErrorKind::HostUnreachable
            | std::io::ErrorKind::NetworkUnreachable
    )
}

/// Returns what the client says of an answer of `status` to `call` from `server` whose body is no envelope and no page of the feed: `away` for a status of the 5xx kind or one of [`LATER`], as where a gateway answered for a server that did not, with what [`Call::again`] says; `usage` for any other, since what answers at that address does not answer as the server does, and the call made again meets it again.
fn unread(status: u16, call: &Call<'_>, server: &Server) -> Stop {
    let details = Map::from_iter([("status".to_owned(), Value::from(status))]);
    if (500..600).contains(&status) || LATER.contains(&status) {
        return Stop::of(
            Refusal::new(
                Code::Away,
                &format!(
                    "What answered at `{}` answered {status}, and not as the server does.",
                    server.url()
                ),
            )
            .with_details(details),
            &call.again(),
        );
    }
    Stop::of(
        Refusal::new(
            Code::Usage,
            &format!(
                "What answered at `{}`, the address that {} holds, answered {status}, and not as the server does.",
                server.url(),
                server.whence()
            ),
        )
        .with_details(details),
        &serving(server),
    )
}

#[cfg(test)]
mod tests;
