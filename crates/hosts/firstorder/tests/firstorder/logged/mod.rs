// SPDX-License-Identifier: Apache-2.0
//! The program's one logger, as the built program writes it: each log line one JSON object on standard error, at the level that `FIRSTORDER_LOG` says, and standard output the answer alone.

use std::str::FromStr;

use cli::LOG_VARIABLE;
use serde_json::{Value, json};
use tokio::runtime;
use wire::Time;
use wire::board::CardId;

use crate::captured::Captured;
use crate::organisations::made;
use crate::policy::folder;
use crate::running::{Running, program};
use crate::schema::admitted;
use crate::serve::{LOCAL, SCHEMA, beating, engine_of, fresh, halted};
use crate::served_engine::due_long_ago;

/// A log line read, and the engine's expected: one file, which the program's own unit tests reach too.
#[path = "../../shared/logged.rs"]
mod shared;

pub(crate) use shared::{ENGINE, engine, logged, ours};

/// Begins to keep in the test's memory what this thread logs at `info` and above, each line one JSON object that [`logged`] reads, as the program's own logger writes it.
pub(crate) fn captured() -> Captured {
    Captured::by(|kept| {
        tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .with_writer(kept)
            .finish()
    })
}

/// Returns the log line, as [`logged`] reads it, of a new connection to a database that is not there now, though the program opened it: at `warn`, with Postgres's code for that, `3D000`, and no name of the database's, its host's or its user's.
pub(crate) fn no_database() -> Value {
    json!({
        "level": "WARN",
        "event": "database.connection",
        "outcome": "failed",
        "code": "3D000",
        "target": "firstorder_pg::failure",
    })
}

/// Whether `line` of the program's standard error is one that its engine leaves once its database is gone: the engine's log line of a beat that met its store lost, of the portion of one in the organisation `local`, of the taking of what arrived there, or of a lease that it could not give back, the board's store's or the flow's; or that of the connection that was not made, [`no_database`].
pub(crate) fn lost(line: &str) -> bool {
    let line = logged(line);
    line == no_database()
        || ["board_lost", "flow_lost"].iter().any(|code| {
            line == engine("engine.beat", None, None, code)
                || line == engine("engine.portion", Some(LOCAL), None, code)
                || line == engine("engine.take", Some(LOCAL), None, code)
                || line == engine("engine.give_back", None, None, code)
        })
}

/// Returns `line`, the engine's log line of a card that it failed to advance, without since when the card has failed, which the store's clock gives, once that reads as a time.
pub(crate) fn untimed(mut line: Value) -> Value {
    let since = line
        .as_object_mut()
        .and_then(|fields| fields.remove("failing_since"));
    let read = since.map(serde_json::from_value::<Time>);
    assert!(matches!(read, Some(Ok(_))), "{line}: {read:?}");
    line
}

/// A served program at its loudest logging prints its sayings and its answer on standard output, and nothing else, and each of its log lines is a JSON object on standard error, of its own targets alone.
///
/// Scenario: `local` is made on an empty test database with a made-up policy, and a card that the board does not hold is due there since long ago; a program runs its engine on it with `FIRSTORDER_LOG` at `trace`, every line of the program's own targets, and is sent a request to end once it says that it beats.
///
/// Expected behavior:
/// - it says first that it beats, and exits 0;
/// - each line between that and its answer is a saying that the committed schema admits, and its last line is its answer, which the committed schema of `serve` admits;
/// - each line of its standard error is a JSON object with its time and its level, among them the engine's log line that it did not advance the card, `no_such_card`, with since when the card has failed;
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
    let policy = folder("served at its loudest", "OPS", "grace@example.com");
    made(&test, &policy);
    runtime.block_on(due_long_ago(&test, &[(LOCAL, card)]));
    let mut command = engine_of(&test);
    command.env(LOG_VARIABLE, "trace");
    let running = beating(&mut command);

    let (exit, answer, _, errors) = halted(running, "TERM");
    runtime.block_on(test.remove()).unwrap();

    assert_eq!(exit, Some(0), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    let lines: Vec<Value> = errors.iter().map(|line| logged(line)).collect();
    assert!(
        lines.iter().all(|line| line["level"].is_string()),
        "{errors:?}"
    );
    assert!(lines.iter().all(ours), "{errors:?}");
    let failed = engine("engine.advance", Some(LOCAL), Some(card), "no_such_card");
    let mut advances = lines
        .into_iter()
        .filter(|line| line["event"] == "engine.advance");
    assert_eq!(advances.next().map(untimed), Some(failed), "{errors:?}");
}

/// At a bare level, the program writes no log line of a dependency, so nothing that its database's address gave the database's driver reaches standard error.
///
/// Scenario: `dev replay` is run on the address of a socket's folder that does not exist, which gives the driver a parameter that it does not know, once with `FIRSTORDER_LOG` at `warn` and once at `trace`.
///
/// Expected behavior:
/// - each is refused `away`, its one line of standard output;
/// - each line of standard error is a log line of the program's own targets, and none holds the parameter's value.
#[test]
fn a_bare_level_writes_nothing_that_a_dependency_was_given() {
    let run = |level: &str| {
        let mut command = program(&["dev", "replay"]);
        command.env(
            cli::DATABASE_VARIABLE,
            "postgres:///replayed?host=/firstorder-no-such-folder&colour=unasked",
        );
        command.env(LOG_VARIABLE, level);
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
        command.env(LOG_VARIABLE, value);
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
    let told = json!({"level": "WARN", "event": "logging.unread", "outcome": "default", "variable": "FIRSTORDER_LOG", "target": "firstorder::logging"});
    assert_eq!(lines, [told]);
    assert!(!errors.contains("loud"), "{errors}");
    for line in String::from_utf8_lossy(&loudest.stderr).lines() {
        logged(line);
    }
}
