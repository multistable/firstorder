// SPDX-License-Identifier: Apache-2.0
//! How long a walk lasts over a server that answers as late as the walk waits for it, beside how long the command's words say that it may.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

use client::{Call, Response, Stop, Transport};
use firstorder_cli::{Pace, Refused, Rested, Timer};
use serde_json::json;

use super::server::{Server, line, played};
use super::{LINE, paced, walked};

/// The time that a walk and its server share: it passes as the walk rests, and as the server takes its own to answer.
#[derive(Clone, Default)]
struct Shared(Rc<Cell<Duration>>);

impl Shared {
    /// Lets `time` pass.
    fn pass(&self, time: Duration) {
        self.0.set(self.0.get() + time);
    }
}

impl Pace for Shared {
    fn begin(&self) -> Result<Box<dyn Timer>, Box<Refused>> {
        Ok(Box::new(self.clone()))
    }
}

impl Timer for Shared {
    fn passed(&self) -> Duration {
        self.0.get()
    }

    fn rest(&mut self, time: Duration) -> Rested {
        self.pass(time);
        Rested::Whole
    }
}

/// A server that is away for a while before each of its answers, and then takes its time to give it.
struct Late {
    /// The time that it shares with the walk.
    time: Shared,
    /// Of each answer to come, for how many seconds after the one before it the server is away, and how many it then takes; none of either once these are given.
    answers: RefCell<VecDeque<(u64, u64)>>,
    /// When the last answer was given.
    since: Cell<Duration>,
    /// What refuses a call while the server is away.
    away: Server,
    /// What answers it else.
    back: Server,
}

impl Transport for Late {
    fn call(&self, call: &Call<'_>) -> Result<Response, Box<Stop>> {
        let next = self.answers.borrow().front().copied();
        let (away, takes) = next.unwrap_or_default();
        if self.time.passed() < self.since.get() + Duration::from_secs(away) {
            return self.away.call(call);
        }
        self.answers.borrow_mut().pop_front();
        self.time.pass(Duration::from_secs(takes));
        self.since.set(self.time.passed());
        self.back.call(call)
    }
}

/// Walks a card by `typed` over a server that gives the walk one step at each read, as late as `answers` say, and returns the exit status and how many seconds the walk lasted.
fn lasted(typed: &str, answers: [(u64, u64); 8]) -> (u8, u64) {
    let time = Shared::default();
    let closed = vec![line(109, "card.closed", json!({"how": "answer"}))];
    let steps = ["created", "begun", "claimed", "started", "ended"].map(|step| played(&[step]));
    let [created, begun, claimed, started, ended] = steps;
    let server = Late {
        time: time.clone(),
        answers: RefCell::new(answers.into()),
        since: Cell::default(),
        away: Server::giving([]).then_away(),
        back: Server::giving([created, begun, claimed, started, ended, closed]),
    };

    let (exit, _, _) = paced(typed, &server, &time);

    (exit, time.passed().as_secs())
}

/// A walk lasts no longer than the command's help says, and the fix of a walk that was stopped, both where the server answers each thing at the last moment and where it is slow alone.
///
/// Scenario: a walk with no `--within` has its create, each of its five steps, its close and the close's line answered by a call that begins as the longest wait for it ends, and takes the 30 seconds that a call may; one with `--within 60` has its first four steps at once, and its turn's end so, as the 60 seconds end, then the close and its line; and one with `--within 60` has its create answered 30 seconds after that time, by a server that takes 30 for each answer after it.
///
/// Expected behavior:
/// - the first passes after 1100 seconds, and the second after 170, 110 past its time;
/// - the third fails, having asked for no step once its time was past: it lasts the 30 seconds of its close more;
/// - the help and the fix say each of the two longest times, the one in minutes begun.
#[test]
fn a_walk_lasts_no_longer_than_its_words_say() {
    let bounded = format!("{LINE} --within 60");
    let (at_once, slow) = ((0, 0), (0, 30));

    let (whole, longest) = lasted(
        LINE,
        [30, 30, 60, 300, 300, 120, 10, 10].map(|wait| (wait, 30)),
    );
    let (passed, past) = lasted(
        &bounded,
        [
            at_once,
            at_once,
            at_once,
            at_once,
            at_once,
            (60, 30),
            (10, 30),
            (10, 30),
        ],
    );
    let failed = lasted(
        &bounded,
        [(30, 30), slow, slow, slow, slow, slow, slow, slow],
    );

    assert_eq!((whole, longest), (0, 1100));
    assert_eq!((passed, past), (0, 170));
    assert_eq!(failed, (6, 90));
    let (_, _, help) = walked("describe smoke", &Server::giving([]), None);
    let (_, _, stopped) = walked(LINE, &Server::giving([]), Some(0));
    for says in [&help["result"]["command"]["says"], &stopped["fix"]] {
        let says = says.as_str().unwrap();
        for said in [
            format!("up to {} seconds longer than `--within`", past - 60),
            format!("up to {} minutes with no `--within`", longest.div_ceil(60)),
        ] {
            assert!(says.contains(&said), "{said}: {says}");
        }
    }
}
