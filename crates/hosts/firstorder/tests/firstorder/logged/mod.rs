// SPDX-License-Identifier: Apache-2.0
//! The program's one logger, as the built program writes it: each log line one JSON object on standard error, at the level that `FIRSTORDER_LOG` says, and standard output the answer alone.

use std::str::FromStr;

use serde_json::{Value, json};
use tokio::runtime;
use wire::board::CardId;

use crate::policy::folder;
use crate::running::{LOGGING, Running, program};
use crate::schema::admitted;
use crate::serve::{LOOPBACK, SCHEMA, VARIABLE, asked, fresh, halted, on, serve, started};
use crate::served_engine::due_long_ago;

/// The target of the engine's log lines: the module of the program that writes them.
const ENGINE: &str = "firstorder::logging::engine";

/// Returns the log line `line` of the program's standard error as JSON, without its time: it fails the test where the line is no JSON object, or holds no time.
pub(crate) fn logged(line: &str) -> Value {
    let mut logged: Value =
        serde_json::from_str(line).unwrap_or_else(|_| panic!("a log line is JSON: {line}"));
    let time = logged
        .as_object_mut()
        .and_then(|fields| fields.remove("timestamp"));
    assert!(time.is_some(), "a log line holds its time: {line}");
    logged
}

/// Returns the engine's log line of a failure, as [`logged`] reads it: at `warn`, of the event (of a log line) `event` that failed, of `card` where it names one, with `code`.
pub(crate) fn engine(event: &str, card: Option<CardId>, code: &str) -> Value {
    let mut line = json!({"level": "WARN", "event": event, "outcome": "failed"});
    if let Some(card) = card {
        line["card"] = json!(card.to_string());
    }
    line["code"] = json!(code);
    line["target"] = json!(ENGINE);
    line
}

/// Whether `line` of the program's standard error is the engine's log line of a beat that met its store lost: the board's store's, or the flow's.
pub(crate) fn lost(line: &str) -> bool {
    let line = logged(line);
    ["board_lost", "flow_lost"]
        .iter()
        .any(|code| line == engine("engine.beat", None, code))
}

/// A served program at its loudest logging prints its sayings and its answer on standard output, and nothing else, and each of its log lines is a JSON object on standard error, of its own targets alone.
///
/// Scenario: a test database is brought to the program's tables with a card due long ago that the board does not hold; a program serves a made-up policy on it with `FIRSTORDER_LOG` at `trace`, every line of the program's own targets, is asked `/readyz` where it says that it listens, and is sent a request to end.
///
/// Expected behavior:
/// - it says where it listens first, is ready, and exits 0;
/// - each line between that and its answer is a saying that the committed schema admits, and its last line is its answer, which the committed schema of `serve` admits;
/// - each line of its standard error is a JSON object with its time and its level, among them the engine's log line that it did not advance the card, `no_such_card`;
/// - the target of each opens with `firstorder`: a bare level writes no line of a dependency, the database's driver's either.
#[test]
fn a_served_program_at_its_loudest_prints_its_sayings_and_its_answer_alone() {
    // No `async fn`, since the rule that names this test as its case finds it by its `fn` line: it runs a runtime of its own.
    let runtime = runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let test = runtime.block_on(fresh());
    let card = CardId::from_str("00000000-0000-0000-0000-000000000098").unwrap();
    runtime.block_on(due_long_ago(&test, card));
    let policy = folder("served at its loudest", "OPS", "grace@example.com");
    let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
    command.env(LOGGING, "trace");
    test.hand_to(&mut command, VARIABLE);
    let (running, listen) = started(&mut command);

    let ready = asked(listen, "/readyz");
    let (exit, answer, _, errors) = halted(running, "TERM");
    runtime.block_on(test.remove()).unwrap();

    assert_eq!((ready, exit), (200, Some(0)), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    let lines: Vec<Value> = errors.iter().map(|line| logged(line)).collect();
    assert!(
        lines.iter().all(|line| line["level"].is_string()),
        "{errors:?}"
    );
    let advanced = engine("engine.advance", Some(card), "no_such_card");
    assert!(lines.contains(&advanced), "{errors:?}");
    assert!(lines.iter().all(ours), "{errors:?}");
}

/// Whether the target of `line`, a log line read as JSON, is the program's own: its module path opens with `firstorder`.
fn ours(line: &Value) -> bool {
    line["target"]
        .as_str()
        .is_some_and(|target| target.starts_with("firstorder"))
}

/// At a bare level, the program writes no log line of a dependency, so nothing that its database's address gave the database's driver reaches standard error.
///
/// Scenario: `doctor --replay` is run on the address of a socket's folder that does not exist, which gives the driver a parameter that it does not know, once with `FIRSTORDER_LOG` at `warn` and once at `trace`.
///
/// Expected behavior:
/// - each is refused `away`, its one line of standard output;
/// - each line of standard error is a log line of the program's own targets, and none holds the parameter's value.
#[test]
fn a_bare_level_writes_nothing_that_a_dependency_was_given() {
    let run = |level: &str| {
        let mut command = program(&["doctor", "--replay"]);
        command.env(
            cli::DATABASE_VARIABLE,
            "postgres:///replayed?host=/firstorder-no-such-folder&colour=unasked",
        );
        command.env(LOGGING, level);
        Running::spawn(&mut command).output()
    };

    for output in ["warn", "trace"].map(run) {
        let printed = String::from_utf8_lossy(&output.stdout);
        let answer: Value = serde_json::from_str(printed.trim_end_matches('\n')).unwrap();
        let errors = String::from_utf8_lossy(&output.stderr);
        assert_eq!(answer["error"]["code"], "away", "{printed}");
        assert!(
            errors.lines().map(logged).all(|line| ours(&line)),
            "{errors}"
        );
        assert!(!errors.contains("unasked"), "{errors}");
    }
}

/// A value of `FIRSTORDER_LOG` that the filter does not read leaves the default in force, and is told by one log line that names the variable and not the value; the answer stands alone on standard output.
///
/// Scenario: the program is run with `describe`, once with `FIRSTORDER_LOG` at a level that is none, and once at `trace`.
///
/// Expected behavior:
/// - each exits 0, with one line on standard output, which the committed schema of `describe` admits;
/// - the first's standard error holds one log line, at `warn`, of the program's own target: `logging.unread`, which keeps the `default`, of the variable `FIRSTORDER_LOG`, and nothing of the value;
/// - the second's standard error holds nothing but log lines, each a JSON object with its time.
#[test]
fn a_value_that_is_not_read_is_one_log_line_and_the_answer_stands() {
    let run = |value: &str| {
        let mut command = program(&["describe"]);
        command.env(LOGGING, value);
        Running::spawn(&mut command).output()
    };

    let [unread, loudest] = ["firstorder=loud", "trace"].map(run);

    for output in [&unread, &loudest] {
        let printed = String::from_utf8_lossy(&output.stdout);
        let answer: Value = serde_json::from_str(printed.trim_end_matches('\n')).unwrap();
        assert_eq!(output.status.code(), Some(0), "{printed}");
        assert!(admitted(crate::SCHEMA, &answer), "{printed}");
    }
    let errors = String::from_utf8_lossy(&unread.stderr);
    let lines: Vec<Value> = errors.lines().map(logged).collect();
    let told = json!({"level": "WARN", "event": "logging.unread", "outcome": "default", "variable": LOGGING, "target": "firstorder::logging"});
    assert_eq!(lines, [told]);
    assert!(!errors.contains("loud"), "{errors}");
    for line in String::from_utf8_lossy(&loudest.stderr).lines() {
        logged(line);
    }
}
