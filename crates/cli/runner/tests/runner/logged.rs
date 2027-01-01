// SPDX-License-Identifier: Apache-2.0
//! The log lines of the loop: one at `warn` as it starts, where it checks no work order; one for each thing that went wrong, each time that it did; and none that holds what a launcher said.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use client::Stop;
use firstorder_runner::testing::{EngineKey, Fault, LauncherInMemory, Play, ProgramOfAPool};
use firstorder_runner::{Orders, Runner, Unanswered, Went, Word};
use serde_json::{Value, json};
use tracing_subscriber::fmt;
use wire::Code;
use wire::flow::ReturnedLoss;

use crate::answers::holding_two;
use crate::made::{attempt, claim, last_time, runner};

/// What a logger wrote. Its clones are the same.
#[derive(Clone, Default)]
pub(crate) struct Kept(Arc<Mutex<Vec<u8>>>);

impl Kept {
    /// Returns the text of it so far.
    pub(crate) fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Returns each log line, without its time and its target, that the runner writes as it registers and goes round `rounds` times, after the one that says that it checks no work order, which it writes first.
fn lines_of(program: &ProgramOfAPool, launcher: &LauncherInMemory, rounds: usize) -> Vec<Value> {
    let mut lines = lines_by(&runner(), program, launcher, rounds);
    assert_eq!(lines.remove(0), unchecked());
    lines
}

/// Returns the log line of a runner that was given no key.
fn unchecked() -> Value {
    json!({
        "level": "WARN",
        "event": "runner.orders",
        "outcome": "unchecked",
        "org": "acme",
        "pool": "default",
    })
}

/// Returns each log line, without its time and its target, that `runner` writes as it registers and goes round `rounds` times.
fn lines_by(
    runner: &Runner,
    program: &ProgramOfAPool,
    launcher: &LauncherInMemory,
    rounds: usize,
) -> Vec<Value> {
    let mut asked = 0;
    let rest = |_: Went| {
        asked += 1;
        if asked > rounds {
            Word::Retire
        } else {
            Word::GoOn
        }
    };

    written(|| {
        let _ = runner.run(program, launcher, last_time, rest);
    })
}

/// Returns each log line, without its time and its target, that is written while `act` runs.
pub(crate) fn written(act: impl FnOnce()) -> Vec<Value> {
    let kept = Kept::default();
    let writer = kept.clone();
    let logger = fmt()
        .json()
        .flatten_event(true)
        .with_writer(move || writer.clone())
        .finish();

    tracing::subscriber::with_default(logger, act);

    kept.text()
        .lines()
        .map(|line| {
            let mut line = serde_json::from_str::<Value>(line).unwrap();
            let fields = line.as_object_mut().unwrap();
            fields.remove("timestamp").unwrap();
            fields.remove("target").unwrap();
            line
        })
        .collect()
}

/// A runner that was given no key to check its work orders by says so once, as it starts, before any call, and one that was given it says nothing of it.
///
/// Scenario: a runner with no key registers, which nothing answers, registers again, and goes round twice; and so does one that was given the engine's key.
///
/// Expected behavior:
/// - the first writes two lines, at `warn`: that it checks no order, with its organisation and its pool, and then that a call was not answered, and which;
/// - the second writes the second line alone.
#[test]
fn a_runner_with_no_key_says_once_as_it_starts_that_it_checks_no_order() {
    let keyed = Runner {
        orders: Orders::SignedBy(Arc::new(EngineKey::read(&"k".repeat(43)).unwrap())),
        ..runner()
    };

    let written = [runner(), keyed].map(|runner| {
        let program = ProgramOfAPool::new(runner.id.clone());
        program.play(vec![Play::Return(Err(Unanswered::Away))]);
        lines_by(&runner, &program, &LauncherInMemory::default(), 3)
    });

    let away = json!({
        "level": "WARN",
        "event": "runner.call",
        "outcome": "failed",
        "org": "acme",
        "pool": "default",
        "call": "register",
        "code": "away",
    });
    assert_eq!(written, [vec![unchecked(), away.clone()], vec![away]]);
}

/// An attempt that cannot be removed is a log line at `warn`, each time that its removal fails.
///
/// Scenario: a pool holds card 1's and card 2's attempts, both stopped, and neither can be removed; the runner registers and goes round twice.
///
/// Expected behavior:
/// - each round writes two lines, and no other: one at `warn` for each of the two, with the organisation, the pool and the attempt, and none of what the launcher said.
#[test]
fn an_attempt_that_cannot_be_removed_is_a_warning_each_time() {
    let (program, launcher) = holding_two();
    program.stop(attempt(1));
    program.stop(attempt(2));
    launcher.fail_at([1, 2].map(|card| Fault::Removing(attempt(card))).to_vec());

    let lines = lines_of(&program, &launcher, 2);

    let line = |card: u128| {
        json!({
            "level": "WARN",
            "event": "runner.remove",
            "outcome": "failed",
            "org": "acme",
            "pool": "default",
            "card": attempt(card).card,
            "turn": "1",
            "attempt": "1",
        })
    };
    assert_eq!(lines, [line(1), line(2), line(1), line(2)]);
}

/// What else went wrong is a log line at `warn` each time, by its code where it has one, and never by what a launcher said.
///
/// Scenario: a runner registers, which nothing answers, and registers again; it goes round, and its `claim` is lost; it goes round again, and its `claim` is refused as `busy`; it goes round once more, and its `claim` is answered with a `bug`; and it goes round twice more, where what its pool holds cannot be read. Another, of a pool of its own, registers and goes round, and card 1's attempt, which is offered, cannot be started; and another, whose pool holds two attempts, goes round once card 1's crashed, and its return is answered with a `bug`, and once more, and its return is lost.
///
/// Expected behavior:
/// - each call that nothing answered is a line, which names the call, `away`, and each that was refused, and is made again, is one, by its code, `busy` and `bug`;
/// - each pool that could not be read is a line;
/// - the attempt that was not started is a line, with its code, `launcher_failed`, and the one that could not be handed back is one, with `bug`;
/// - the return that nothing answered is the line of a call.
#[test]
fn what_else_went_wrong_is_a_warning_each_time() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    launcher.fail_at(vec![Fault::Reading]);
    let lost = Play::Return(Err(Unanswered::Away));
    let refused = |code| {
        let stop = Stop::new(code, "Not now.", "Call again.");
        Play::Return(Err(Unanswered::Refused(Box::new(stop))))
    };
    program.play(vec![
        lost.clone(),
        Play::Answer,
        lost,
        refused(Code::Busy),
        refused(Code::Bug),
    ]);

    let mut lines = lines_of(&program, &launcher, 6);
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    launcher.fail_at(vec![Fault::Starting(attempt(1))]);
    lines.extend(lines_of(&program, &launcher, 1));
    let (program, launcher) = holding_two();
    launcher.lose(attempt(1), ReturnedLoss::Crashed);
    program.play(vec![
        Play::Answer,
        refused(Code::Bug),
        Play::Answer,
        Play::Return(Err(Unanswered::Away)),
    ]);
    lines.extend(lines_of(&program, &launcher, 2));

    let line = |event: &str| {
        json!({
            "level": "WARN",
            "event": event,
            "outcome": "failed",
            "org": "acme",
            "pool": "default",
        })
    };
    let unanswered = |call: &str, code: &str| {
        let mut unanswered = line("runner.call");
        unanswered["call"] = json!(call);
        unanswered["code"] = json!(code);
        unanswered
    };
    let of_the_attempt = |event: &str, code: &str| {
        let mut of_it = line(event);
        of_it["card"] = json!(attempt(1).card);
        of_it["turn"] = json!("1");
        of_it["attempt"] = json!("1");
        of_it["code"] = json!(code);
        of_it
    };
    let unread = line("runner.list");
    assert_eq!(
        lines,
        [
            unanswered("register", "away"),
            unread.clone(),
            unanswered("claim", "away"),
            unread.clone(),
            unanswered("claim", "busy"),
            unread.clone(),
            unanswered("claim", "bug"),
            unread.clone(),
            unread,
            of_the_attempt("runner.start", "launcher_failed"),
            of_the_attempt("runner.return", "bug"),
            unanswered("return", "away"),
        ]
    );
}
