// SPDX-License-Identifier: Apache-2.0
//! The server that stands in for the real one when a test makes calls, answers them and keeps them, written once: the crate hands it up under the feature `testing`, for its own tests, the command line's, the scripted turn's and the program's. The command line's default program carries a server of its own that no test calls, since it must be a static.

use std::cell::RefCell;
use std::collections::VecDeque;

use serde_json::{Value, json};
use wire::board::{CardFilter, Seq};
use wire::flow::AttemptRef;
use wire::{Code, Credentials, CredentialsFile};

use crate::{Call, Filed, Response, Server, Stop, Transport, found};

/// Returns the read of the page of a list of cards that `filter` narrows, after the card that the line `after` created and of `limit` cards at the most, as [`Answering::calls`] writes it.
fn list(filter: &CardFilter, after: Option<Seq>, limit: usize) -> Value {
    let CardFilter {
        board,
        role,
        owner,
        holder,
        tag,
        r#type,
    } = filter;
    json!({"list": {
        "board": board,
        "role": role,
        "owner": owner,
        "holder": holder,
        "tag": tag,
        "type": r#type,
        "after": after,
        "limit": limit,
    }})
}

/// Returns the text of a laptop's token of `organisation`, which no server keeps.
fn token_of(organisation: &str) -> String {
    format!("fo_laptop_{organisation}_xxxx")
}

/// Returns the answer of a server of status 200 whose body is `body`, with `usage` as what the client says where that is no envelope.
#[must_use]
pub fn response(body: Vec<u8>) -> Response {
    Response {
        status: 200,
        body,
        unread: Stop::new(Code::Usage, "No envelope.", "Mend the address."),
    }
}

/// A server that answers each call with the next of its answers, in their order, and keeps each call that it was given, written as JSON. Called once more than it has answers, it refuses with `bug`.
pub struct Answering {
    /// What it answers, in order.
    answers: RefCell<VecDeque<Result<Response, Box<Stop>>>>,
    /// Each call, as JSON.
    calls: RefCell<Vec<Value>>,
    /// Which server it is, where a test says; else that no server is named.
    server: Result<Server, Box<Stop>>,
    /// The attempt by whose token it is called, where a turn calls it.
    attempt: Option<AttemptRef>,
}

impl Answering {
    /// Returns the server that answers `answers`, in their order, has been given no call, and is named nowhere.
    #[must_use]
    pub fn new(answers: Vec<Result<Response, Box<Stop>>>) -> Self {
        Self {
            answers: RefCell::new(answers.into()),
            calls: RefCell::new(Vec::new()),
            server: Err(Box::new(Stop::new(
                Code::NotSignedIn,
                "No server is named.",
                "Name a server.",
            ))),
            attempt: None,
        }
    }

    /// Returns the server, called by the turn that `attempt` is of.
    #[must_use]
    pub fn called_by(self, attempt: AttemptRef) -> Self {
        Self {
            attempt: Some(attempt),
            ..self
        }
    }

    /// Returns this server at `address`, as the two variables name it, with a token of the organisation `acme`, for a test of what names the server that it calls.
    #[must_use]
    pub fn at(self, address: &str) -> Self {
        let (url, token) = (address.into(), token_of("acme").into());
        Self {
            server: found(Some(url), Some(token), || Filed::Missing(None)),
            ..self
        }
    }

    /// Returns this server at `address`, as a credentials file holds it, with a token of `organisation`: of `local`, at an address of this machine, as `up` leaves it there.
    #[must_use]
    pub fn filed(self, address: &str, organisation: &str) -> Self {
        let first = Credentials {
            url: address.to_owned(),
            token: token_of(organisation),
        };
        let credentials = CredentialsFile {
            first,
            others: Vec::new(),
        };
        let path = "/home/ada/credentials.toml".to_owned();
        Self {
            server: found(None, None, || Filed::Read { path, credentials }),
            ..self
        }
    }

    /// Returns each call that it was given, in their order, written as JSON: a create's `create` and `key`; a send's `card`, `command`, `key` and `expect`; a read's `read`; `why` for a read of why a card waits; for a read of the list of cards, `list`, with each thing that may narrow it, its `after` and its `limit`; for one of the list of asks, `asks`, with its `card`, its `after` and its `limit`; for a read of the feed, `feed`, with its `after` and its `card`; for the read of the policy, which carries nothing, the text `policy` alone, as `state` is for that of how the organisation stands, and `ready` and `caller` are for the two that `doctor` alone makes; for a read of the list of repositories, `repositories`, with its `after` and its `limit`, and for one of a repository, its `repository`; for a read of the list of tokens, `tokens`, with its `after` and its `limit`, and for the end of one, its `end_token`; for a call of a pool, `pool`, and what it says under its name, `register`, `claim`, `return` or `retire`; and, for a call of a turn, its `card` and its `turn`, and what it says under its name, `report` or `end`.
    #[must_use]
    pub fn calls(&self) -> Vec<Value> {
        self.calls.borrow().clone()
    }
}

impl Transport for Answering {
    fn attempt(&self) -> Option<AttemptRef> {
        self.attempt
    }

    fn call(&self, call: &Call<'_>) -> Result<Response, Box<Stop>> {
        let written = match *call {
            Call::Create { create, key } => json!({"create": create, "key": key.as_str()}),
            Call::Send {
                card,
                command,
                key,
                expect,
            } => json!({"card": card, "command": command, "key": key.as_str(), "expect": expect}),
            Call::Read { card } => json!({"read": card}),
            Call::Why { card } => json!({"why": card}),
            Call::List {
                filter,
                after,
                limit,
            } => list(filter, after, limit),
            Call::Asks { card, after, limit } => {
                json!({"asks": {"card": card, "after": after, "limit": limit}})
            }
            Call::Feed { after, card } => json!({"feed": {"after": after, "card": card}}),
            Call::Policy => json!("policy"),
            Call::State => json!("state"),
            Call::Ready => json!("ready"),
            Call::Caller => json!("caller"),
            Call::Repositories { after, limit } => {
                json!({"repositories": {"after": after, "limit": limit}})
            }
            Call::Repository { repository } => json!({"repository": repository}),
            Call::Tokens { after, limit } => {
                json!({"tokens": {"after": after, "limit": limit}})
            }
            Call::EndToken { token } => json!({"end_token": token}),
            Call::Register { pool, call } => json!({"pool": pool, "register": call}),
            Call::Claim { pool, call } => json!({"pool": pool, "claim": call}),
            Call::Return { pool, call } => json!({"pool": pool, "return": call}),
            Call::Retire { pool, call } => json!({"pool": pool, "retire": call}),
            Call::Report { card, turn, call } => {
                json!({"card": card, "turn": turn, "report": call})
            }
            Call::End { card, turn, call } => json!({"card": card, "turn": turn, "end": call}),
        };
        self.calls.borrow_mut().push(written);
        self.answers.borrow_mut().pop_front().unwrap_or_else(|| {
            Err(Box::new(Stop::bug(
                "The stand-in server was called once more than it has answers.",
            )))
        })
    }

    fn server(&self) -> Result<&Server, Box<Stop>> {
        self.server.as_ref().map_err(Clone::clone)
    }
}
