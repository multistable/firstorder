// SPDX-License-Identifier: Apache-2.0
//! The server that stands in for the real one where a test walks a card over it, the lines of a card's log that it gives, and the keys that the walk is made under.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::LazyLock;

use client::testing::response;
use client::{Call, Response, Stop, Transport};
use firstorder_cli::{Keys, Refused};
use serde_json::{Value, json};
use wire::board::{CardCreated, CardId, CommandKey, Committed};
use wire::{Code, Envelope, Refusal, Sample};

/// The card of each walk, whose id is made of the first key.
pub(super) static CARD: LazyLock<CardId> = LazyLock::new(|| client::card(&"k1".parse().unwrap()));

/// The line of the log before the first that the create wrote.
pub(super) const BEFORE: u64 = 100;

/// Keys that make `k1`, then `k2`, and so on.
#[derive(Default)]
pub(super) struct Keyed(Cell<u32>);

impl Keys for Keyed {
    fn fresh(&self) -> Result<CommandKey, Box<Refused>> {
        self.0.set(self.0.get() + 1);
        Ok(format!("k{}", self.0.get()).parse().unwrap())
    }
}

/// Returns the line `seq` of the walk's card, as the feed gives it: `kind` with `payload`, written 10 milliseconds after the line before it.
pub(super) fn line(seq: u64, kind: &str, payload: Value) -> Value {
    let after = (seq - BEFORE - 1) * 10;
    let mut line = json!({
        "seq": seq,
        "card": *CARD,
        "revision": 1,
        "at": format!("2026-12-31T12:00:00.{after:03}Z"),
        "kind": kind,
    });
    line["payload"] = payload;
    line
}

/// Returns the line of a scripted turn that shows each of `steps`, in their order.
pub(super) fn played(steps: &[&str]) -> Vec<Value> {
    let of = json!({"turn": 1, "attempt": 1});
    let with = |more: Value| {
        let mut payload = of.clone();
        let more = more.as_object().unwrap().clone();
        payload.as_object_mut().unwrap().extend(more);
        payload
    };
    let shown = |step: &&str| match *step {
        "created" => {
            let created = serde_json::to_value(CardCreated::sample()).unwrap();
            line(101, "card.created", created)
        }
        "begun" => {
            let began =
                json!({"turn": 1, "session": 1, "kind": "investigate", "occasion": "first"});
            line(103, "turn.started", began)
        }
        "started" => line(104, "attempt.started", of.clone()),
        "claimed" => {
            let claim = with(json!({"pool": "scripted", "runner": "runner-1"}));
            line(105, "attempt.claimed", claim)
        }
        "ended" => {
            let end = with(json!({"how": "completed", "spend": {"usd_micros": 0}}));
            line(108, "turn.ended", end)
        }
        other => panic!("no line of the log shows the step {other}"),
    };
    steps.iter().map(shown).collect()
}

/// A server that answers each create and each close, or refuses it where it is given a code first; that gives a page of the feed for each read, in their order, and then pages with no line; and that keeps each call.
pub(super) struct Server {
    /// What it refuses the creates with, before it answers one.
    creating: RefCell<VecDeque<Code>>,
    /// What it refuses the closes with, before it answers one.
    closing: RefCell<VecDeque<Code>>,
    /// What it refuses the reads with, before it gives a page.
    reading: RefCell<VecDeque<Code>>,
    /// The lines of each page, in the order of the reads.
    pages: RefCell<VecDeque<Vec<Value>>>,
    /// Whether it is away once it has given its pages.
    goes: bool,
    /// Each create, as JSON.
    creates: RefCell<Vec<Value>>,
    /// Each close, as JSON.
    closes: RefCell<Vec<Value>>,
    /// The line after which each read began.
    feeds: RefCell<Vec<u64>>,
}

impl Server {
    /// Returns the server that gives `pages`.
    pub(super) fn giving<const N: usize>(pages: [Vec<Value>; N]) -> Self {
        Self {
            creating: RefCell::default(),
            closing: RefCell::default(),
            reading: RefCell::default(),
            pages: RefCell::new(pages.into()),
            goes: false,
            creates: RefCell::default(),
            closes: RefCell::default(),
            feeds: RefCell::default(),
        }
    }

    /// Returns this server, which refuses the first creates with `codes`.
    pub(super) fn creating<const N: usize>(self, codes: [Code; N]) -> Self {
        let creating = RefCell::new(codes.into());
        Self { creating, ..self }
    }

    /// Returns this server, which refuses the first closes with `codes`.
    pub(super) fn closing<const N: usize>(self, codes: [Code; N]) -> Self {
        let closing = RefCell::new(codes.into());
        Self { closing, ..self }
    }

    /// Returns this server, which refuses the first reads with `codes`.
    pub(super) fn reading<const N: usize>(self, codes: [Code; N]) -> Self {
        let reading = RefCell::new(codes.into());
        Self { reading, ..self }
    }

    /// Returns this server, which is away once it has given its pages.
    pub(super) fn then_away(self) -> Self {
        Self { goes: true, ..self }
    }

    /// Returns each create that it was sent, with its key.
    pub(super) fn creates(&self) -> Vec<Value> {
        self.creates.borrow().clone()
    }

    /// Returns each close that it was sent, with its key.
    pub(super) fn closes(&self) -> Vec<Value> {
        self.closes.borrow().clone()
    }

    /// Returns the line after which each read began, 0 for the log's first.
    pub(super) fn feeds(&self) -> Vec<u64> {
        self.feeds.borrow().clone()
    }

    /// Returns the refusal that comes next of `codes`, or that the server is away, where it is.
    fn refused(&self, codes: &RefCell<VecDeque<Code>>) -> Option<Response> {
        let left = self.goes && self.pages.borrow().is_empty();
        let code = codes.borrow_mut().pop_front();
        let code = code.or_else(|| left.then_some(Code::Away))?;
        let refusal = Refusal::new(code, "The server's sentence.");
        let refused = Envelope::<()>::refused("card", refusal, "The server's fix.", Vec::new());
        Some(response(serde_json::to_vec(&refused).unwrap()))
    }

    /// Returns the answer to a read of the feed after the line `after`: the next page, or a refusal.
    fn page(&self, after: u64) -> Response {
        self.feeds.borrow_mut().push(after);
        if let Some(refused) = self.refused(&self.reading) {
            return refused;
        }
        let lines = self.pages.borrow_mut().pop_front().unwrap_or_default();
        let last = lines.iter().filter_map(|line| line["seq"].as_u64()).max();
        let end = json!({"end": {"why": "closed", "after": last.unwrap_or(after)}});
        let items = lines.into_iter().map(|line| json!({"item": line}));
        let page: Vec<String> = items.chain([end]).map(|line| line.to_string()).collect();
        response(page.join("\n").into_bytes())
    }
}

/// Returns the answer to a command of the walk that wrote the lines `seqs`.
fn committed(seqs: &[u64]) -> Response {
    let committed: Committed =
        serde_json::from_value(json!({"card": *CARD, "revision": 1, "seqs": seqs})).unwrap();
    let answered = Envelope::answered("card", committed, Vec::new());
    response(serde_json::to_vec(&answered).unwrap())
}

impl Transport for Server {
    fn call(&self, call: &Call<'_>) -> Result<Response, Box<Stop>> {
        let answered = match *call {
            Call::Create { create, key } => {
                let sent = json!({"create": create, "key": key.as_str()});
                self.creates.borrow_mut().push(sent);
                let refused = self.refused(&self.creating);
                refused.unwrap_or_else(|| committed(&[101, 102]))
            }
            Call::Send {
                card,
                command,
                key,
                expect,
            } => {
                assert_eq!((card, expect), (CARD.to_string().as_str(), None));
                let sent = json!({"command": command, "key": key.as_str()});
                self.closes.borrow_mut().push(sent);
                let refused = self.refused(&self.closing);
                refused.unwrap_or_else(|| committed(&[109]))
            }
            Call::Feed { after, card } => {
                assert_eq!(card, Some(*CARD));
                self.page(after.map_or(0, |seq| seq.get().get()))
            }
            Call::Read { card: _ }
            | Call::Why { card: _ }
            | Call::List {
                filter: _,
                after: _,
                limit: _,
            }
            | Call::Asks {
                card: _,
                after: _,
                limit: _,
            }
            | Call::Policy
            | Call::State
            | Call::Ready
            | Call::Caller
            | Call::Repositories { after: _, limit: _ }
            | Call::Repository { repository: _ }
            | Call::Tokens { after: _, limit: _ }
            | Call::EndToken { token: _ }
            | Call::Register { pool: _, call: _ }
            | Call::Claim { pool: _, call: _ }
            | Call::Return { pool: _, call: _ }
            | Call::Retire { pool: _, call: _ }
            | Call::Report {
                card: _,
                turn: _,
                call: _,
            }
            | Call::End {
                card: _,
                turn: _,
                call: _,
            } => panic!("a walk creates, reads the feed and closes, and makes no other call"),
        };
        Ok(answered)
    }
}
