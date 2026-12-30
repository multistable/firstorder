// SPDX-License-Identifier: Apache-2.0
//! The transport over HTTP: each call made once to the endpoint that it names, of the organisation that the caller's token names, with that token and the command's key in their headers, and in its query the revision that a command expects, or where a page of the feed begins and of which card it is, as `wire::endpoints` publishes them.

use std::time::Duration;

use serde_json::{Map, Value};
use ureq::Agent;
use wire::board::{CardId, CommandKey, Seq};
use wire::endpoints::{
    AFTER, Address, CARD_AT, CLAIM_AT, COMMAND_AT, CREATE_AT, EXPECT, FEED_AT, KEY, Method,
    OF_CARD, REGISTER_AT, RETIRE_AT, RETURN_AT, TOKEN,
};
use wire::object::Id;
use wire::{Code, Refusal};

use crate::call::{Call, Response, Stop, Transport};
use crate::credentials::{Server, Source, URL_VARIABLE};

/// The most bytes of an answer's body that a call reads: the library's own bound for a body read whole, 10 MiB, stated here. A body past it is no envelope.
const BODY: u64 = 10 * 1024 * 1024;

/// The longest that one call of the program may take, from opening its connection to the last byte of its answer: the bound that the program gives [`Http`] for the card commands and `feed`. Past it, nothing answered. A pool's runner has a longer one of its own, since a `claim` may wait at the server for as long as this.
pub const CALL: Duration = Duration::from_secs(30);

/// The transport over HTTP, to the server that was found, or carrying why none was.
pub struct Http {
    /// The server and the token, or why none was found.
    server: Result<Server, Box<Stop>>,
    /// The client of HTTP, which follows no answer elsewhere, takes no proxy from the environment, takes any status as an answer and never tries twice.
    agent: Agent,
}

impl Http {
    /// Returns the transport to `server`, each of whose calls takes `bound` at most, from opening its connection to the last byte of its answer; or the one that refuses each call as `server` says, where no server was found. The program gives it [`CALL`] for the card commands and `feed`, and a pool's runner a longer one.
    #[must_use]
    pub fn new(server: Result<Server, Box<Stop>>, bound: Duration) -> Self {
        let agent = Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .proxy(None)
            .timeout_global(Some(bound))
            .build()
            .into();
        Self { server, agent }
    }

    /// Returns the longest that each of its calls may take, as the library of HTTP holds it.
    #[must_use]
    pub fn bound(&self) -> Option<Duration> {
        self.agent.config().timeouts().global
    }
}

impl Transport for Http {
    fn call(&self, call: &Call<'_>) -> Result<Response, Box<Stop>> {
        let server = self.server.as_ref().map_err(Clone::clone)?;
        let (method, path, key, body) = match *call {
            Call::Create { create, key } => (
                CREATE_AT.method,
                of(server, CREATE_AT),
                Some(key),
                json(create)?,
            ),
            Call::Send {
                card,
                command,
                key,
                expect,
            } => {
                let (name, args) = named(command)?;
                let mut path = of_a_command(server, card, &name);
                if let Some(expect) = expect {
                    path = format!("{path}?{EXPECT}={expect}");
                }
                (COMMAND_AT.method, path, Some(key), args)
            }
            Call::Read { card } => {
                let path = of(server, CARD_AT).replace("{card}", &segment(card));
                (CARD_AT.method, path, None, Vec::new())
            }
            Call::Feed { after, card } => {
                let path = format!("{}{}", of(server, FEED_AT), asked(after, card));
                (FEED_AT.method, path, None, Vec::new())
            }
            Call::Register { pool, call } => of_a_pool(server, REGISTER_AT, pool, json(call)?),
            Call::Claim { pool, call } => of_a_pool(server, CLAIM_AT, pool, json(call)?),
            Call::Return { pool, call } => of_a_pool(server, RETURN_AT, pool, json(call)?),
            Call::Retire { pool, call } => of_a_pool(server, RETIRE_AT, pool, json(call)?),
        };
        let url = format!("{}{path}", server.url());
        let token = format!("Bearer {}", server.token());
        let answered = match method {
            Method::Post => {
                let mut request = self
                    .agent
                    .post(&url)
                    .header("content-type", "application/json")
                    .header(TOKEN, &token);
                if let Some(key) = key {
                    request = request.header(KEY, key.as_str());
                }
                request.send(&body[..])
            }
            Method::Get => self.agent.get(&url).header(TOKEN, &token).call(),
            // No call of this client writes an object yet.
            Method::Put => self
                .agent
                .put(&url)
                .header("content-type", "application/json")
                .header(TOKEN, &token)
                .send(&body[..]),
        };
        let response = answered.map_err(|error| Box::new(unanswered(&error, call, server)))?;
        let status = response.status().as_u16();
        let body = match response.into_body().with_config().limit(BODY).read_to_vec() {
            Ok(body) => body,
            Err(ureq::Error::BodyExceedsLimit(_)) => {
                return Err(Box::new(unread(status, call, server)));
            }
            Err(error) => return Err(Box::new(unanswered(&error, call, server))),
        };
        Ok(Response {
            body,
            unread: unread(status, call, server),
        })
    }
}

/// Returns the path of `address`, one of `wire::endpoints`, with its `{org}` filled in: the organisation that `server`'s token names, so that no call asks one organisation with another's token.
fn of(server: &Server, address: Address) -> String {
    address
        .path
        .replace("{org}", &segment(server.organisation().as_str()))
}

/// Returns the path of the command `name` on `card`, with its `{org}` filled in as [`of`] does.
fn of_a_command(server: &Server, card: &str, name: &str) -> String {
    of(server, COMMAND_AT)
        .replace("{card}", &segment(card))
        .replace("{command}", &segment(name))
}

/// Returns what a call of a pool sends, at `address`, that of one of the four: its method; its path, with its `{org}` filled in as [`of`] does, and its `{pool}` with `pool`; no key, since such a call has none; and `body`, what it says.
fn of_a_pool(
    server: &Server,
    address: Address,
    pool: &Id,
    body: Vec<u8>,
) -> (Method, String, Option<&'static CommandKey>, Vec<u8>) {
    let path = of(server, address).replace("{pool}", &segment(pool.as_str()));
    (address.method, path, None, body)
}

/// Returns the query of a read of the feed that begins after the line `after`, of the lines of `card`, each where it is given, with its `?`; nothing where neither is. A line's number and a card's id hold no character that a query sets apart.
fn asked(after: Option<Seq>, card: Option<CardId>) -> String {
    let after = after.map(|after| format!("{AFTER}={}", after.get()));
    let card = card.map(|card| format!("{OF_CARD}={card}"));
    let asked: Vec<String> = after.into_iter().chain(card).collect();
    if asked.is_empty() {
        return String::new();
    }
    format!("?{}", asked.join("&"))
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

/// Returns `text` as one segment of a path: each byte but a letter, a digit, `-`, `.`, `_` and `~` written as `%` and its two hex digits.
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

/// Returns where the address came from, as a refusal names it.
fn whence(server: &Server) -> String {
    match server.source() {
        Source::Variables => format!("`{URL_VARIABLE}`"),
        Source::File(path) => format!("the credentials file at `{path}`"),
        Source::Given(place) => place.clone(),
    }
}

/// Returns what the client says of `call` to `server` where the library of HTTP gave no answer, as `error` says: `away` alone where another try may mend it, as no connection, a connection that ended or no answer in time, with what [`Call::again`] says; `usage` where something answered that does not speak HTTP as the server does, an address that does not read, or a request that HTTP cannot carry, as a card's name too long for any address; and `bug` for what this transport's own settings rule out, and for what the library may add later, in the library's words.
fn unanswered(error: &ureq::Error, call: &Call<'_>, server: &Server) -> Stop {
    match error {
        ureq::Error::Io(_)
        | ureq::Error::Timeout(_)
        | ureq::Error::HostNotFound
        | ureq::Error::ConnectionFailed => Stop::new(
            Code::Away,
            &format!("The server at `{}` did not answer: {error}.", server.url()),
            &call.again(),
        ),
        ureq::Error::BadUri(_) => Stop::new(
            Code::Usage,
            &format!(
                "The address that {} holds, `{}`, does not read as one.",
                whence(server),
                server.url()
            ),
            &format!(
                "Give {} the server's address, as `http://127.0.0.1:7171`.",
                whence(server)
            ),
        ),
        ureq::Error::Protocol(_) | ureq::Error::LargeResponseHeader(_, _) => Stop::new(
            Code::Usage,
            &format!(
                "What answered at `{}`, the address that {} holds, does not answer as the server does: {error}.",
                server.url(),
                whence(server)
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

/// Returns what to do about an answer at `server`'s address that is not the server's: name the server's address.
fn serving(server: &Server) -> String {
    format!(
        "Give {} the server's address, which `up` says once it serves.",
        whence(server)
    )
}

/// Returns what the client says of an answer of `status` to `call` from `server` whose body is no envelope and no page of the feed: `away` for a status of the 5xx kind, as where a gateway answered for a server that did not, with what [`Call::again`] says; `usage` for any other, since what answers at that address does not answer as the server does, and the call made again meets it again.
fn unread(status: u16, call: &Call<'_>, server: &Server) -> Stop {
    let details = Map::from_iter([("status".to_owned(), Value::from(status))]);
    if (500..600).contains(&status) {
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
                whence(server)
            ),
        )
        .with_details(details),
        &serving(server),
    )
}

#[cfg(test)]
mod tests;
