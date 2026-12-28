// SPDX-License-Identifier: Apache-2.0
//! What the launcher for a machine says of each attempt that its pool holds: what became of its process, how it stands by that, and what the pool's place holds that says neither.

use std::fs::{self, File, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::sync::Arc;

use runner::suite::{PoolUnderTest as _, attempt, claim};
use runner::{Ending, Held, Launcher as _, Process, Standing};
use serde_json::{Value, json};
use tracing_subscriber::fmt;
use wire::flow::{AttemptRef, ReturnedLoss};

use super::pool::{NEVER, OnThisMachine};

/// Returns `attempt`, held, as `standing` says.
pub(super) const fn held(attempt: AttemptRef, standing: Standing) -> Held {
    Held { attempt, standing }
}

/// The launcher says what became of each process that it started, and how its attempt stands by that, and a launcher made anew says the same.
///
/// Scenario: a program runs; one exits with 0, one with 7, and one with 137, the number that a shell gives to an end by the signal 9; and one is ended by that signal.
///
/// Expected behavior:
/// - the first runs;
/// - the next three exited, each with its number: the one with 0 ended, and the other two are lost, crashed;
/// - the last was ended by the signal 9, and did not exit with 137: it is lost, crashed;
/// - of an attempt that was never started there is no process.
#[test]
fn the_launcher_says_what_became_of_each_process() {
    let became = |ends: &str| {
        let pool = OnThisMachine::new(&format!("became-{ends}"), ends, NEVER);
        pool.launcher().start(&claim(attempt(1))).unwrap();
        pool.gone(attempt(1));
        let [one, other] = [pool.launcher(), &pool.made_anew()].map(|launcher| {
            let process = launcher.process(attempt(1)).unwrap().unwrap();
            let [held] = launcher.held().unwrap()[..] else {
                panic!("the pool holds one attempt");
            };
            (process, held.standing)
        });
        assert_eq!(one, other, "{ends}");
        one
    };
    let pool = OnThisMachine::staying("became");
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.settled(attempt(1));

    let runs = pool.made_anew().process(attempt(1));

    let crashed = Standing::Lost(ReturnedLoss::Crashed);
    assert_eq!(runs, Ok(Some(Process::Runs)));
    let listed = pool.launcher().held();
    assert_eq!(listed, Ok(vec![held(attempt(1), Standing::Runs)]));
    for (ends, ending, standing) in [
        ("0", Ending::Exited(0), Standing::Ended),
        ("7", Ending::Exited(7), crashed),
        ("137", Ending::Exited(137), crashed),
        ("killed", Ending::Signalled(9), crashed),
    ] {
        assert_eq!(became(ends), (Process::Ended(ending), standing), "{ends}");
    }
    assert_eq!(pool.launcher().process(attempt(2)), Ok(None));
}

/// An attempt whose start was cut short before its program began is held as one that never started, and can be started.
///
/// Scenario: an attempt's folder stands in the pool's place with all that a start puts there, but that no program ever began in it, as where the runner went between the two; its claim is started.
///
/// Expected behavior:
/// - before the start, its process never began, and the pool holds the attempt, lost since it never started;
/// - after it, the attempt runs, and its program was started once.
#[test]
fn an_attempt_whose_start_was_cut_short_is_started_again() {
    let pool = OnThisMachine::staying("cut-short");
    let folder = pool.folder(attempt(1));
    fs::create_dir(&folder).unwrap();
    for file in ["out", "words"] {
        fs::write(folder.join(file), "").unwrap();
    }

    let before = (pool.launcher().process(attempt(1)), pool.launcher().held());
    let start = pool.launcher().start(&claim(attempt(1)));

    let never = held(attempt(1), Standing::Lost(ReturnedLoss::NeverStarted));
    assert_eq!(before, (Ok(Some(Process::NeverBegan)), Ok(vec![never])));
    assert_eq!(start, Ok(()));
    let runs = held(attempt(1), Standing::Runs);
    assert_eq!(pool.launcher().held(), Ok(vec![runs]));
    assert_eq!(pool.started(attempt(1)), 1);
}

/// An attempt whose folder something shut is held still, as one that runs, since its name says which it is, and a person is told of it once.
///
/// Scenario: of two attempts that ended, the folder of the first is shut to everyone, and the pool is asked twice what it holds; then the folder is open, and it is asked again; then it is shut again, and it is asked twice more.
///
/// Expected behavior:
/// - what became of the first cannot be told while its folder is shut;
/// - the pool holds the two each time, the first as one that runs while its folder is shut, and as one that ended while it is open;
/// - each time that the folder was shut, one log line at `error` names the first, and no other line is written.
#[test]
fn an_attempt_whose_folder_is_shut_is_held_still() {
    let pool = OnThisMachine::new("shut", "0", NEVER);
    for card in [1, 2] {
        pool.launcher().start(&claim(attempt(card))).unwrap();
        pool.gone(attempt(card));
    }
    let log = pool.place().with_file_name("log");
    let logger = fmt().json().flatten_event(true);
    let logger = logger.with_writer(Arc::new(File::create(&log).unwrap()));
    let modes = [0o000, 0o000, 0o700, 0o000, 0o000];

    let listed = tracing::subscriber::with_default(logger.finish(), || {
        modes.map(|mode| {
            let folder = pool.folder(attempt(1));
            fs::set_permissions(folder, Permissions::from_mode(mode)).unwrap();
            let told = pool.launcher().process(attempt(1)).is_ok();
            (told, in_order(pool.launcher().held().unwrap()))
        })
    });

    let expected = modes.map(|mode| {
        let open = mode == 0o700;
        let first = if open {
            Standing::Ended
        } else {
            Standing::Runs
        };
        let two = [held(attempt(1), first), held(attempt(2), Standing::Ended)];
        (open, two.to_vec())
    });
    assert_eq!(listed, expected);
    let written = fs::read_to_string(log).unwrap();
    let lines: Vec<_> = written
        .lines()
        .map(|line| {
            let line = serde_json::from_str::<Value>(line).unwrap();
            ["level", "event", "card", "turn", "attempt"].map(|field| line[field].clone())
        })
        .collect();
    let card = json!(attempt(1).card);
    let line = [
        json!("ERROR"),
        json!("launcher.read"),
        card,
        json!("1"),
        json!("1"),
    ];
    assert_eq!(lines, [line.clone(), line], "{written}");
}

/// Returns `held`, in the order of its attempts, since a launcher promises none.
pub(super) fn in_order(mut held: Vec<Held>) -> Vec<Held> {
    held.sort_unstable_by_key(|one| one.attempt);
    held
}

/// A pool's place that holds what names no attempt is not read as holding none.
///
/// Scenario: the place holds a file whose name is no attempt's; then one whose name writes an attempt's numbers in another way; then a file under an attempt's own name, where a folder should be.
///
/// Expected behavior:
/// - each time, the launcher fails to say what the pool holds.
#[test]
fn what_names_no_attempt_in_the_place_is_a_failure() {
    let pool = OnThisMachine::staying("strangers");
    let own = pool.folder(attempt(1));
    let own = own.file_name().unwrap().to_str().unwrap();

    for stranger in ["notes", &own.replace(".1.1", ".01.1"), own] {
        let path = pool.place().join(stranger);
        fs::write(&path, "").unwrap();
        assert!(pool.launcher().held().is_err(), "{stranger}");
        fs::remove_file(path).unwrap();
    }

    assert_eq!(pool.launcher().held(), Ok(Vec::new()));
}
