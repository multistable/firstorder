// SPDX-License-Identifier: Apache-2.0
//! What signals do to an attempt on a machine: that nothing which the runner does with its own reaches the attempt, and that an end by any of them is known.
//!
//! A program ignores from its first moment what it was started to ignore, and no safe call has a program ignore a signal later. So a test of a runner that ignores one runs twice: once as the test runner starts it, and once as it starts itself again by `stand-in/deaf`, the same test alone, in a process that ignores the signal, where it does what it says.

use std::path::Path;
use std::process::Command;

use nix::sys::signal::{SigSet, Signal};
use runner::suite::{PoolUnderTest as _, attempt, claim};
use runner::{Ending, Launcher as _, Process, Standing};

use super::listed::held;
use super::pool::{NEVER, OnThisMachine, STAND_INS};

/// The variable that a process of these tests has where it was started again, to ignore a signal.
const DEAF: &str = "FIRSTORDER_TEST_DEAF";

/// Returns whether this process was started again, to ignore a signal.
fn deaf() -> bool {
    std::env::var_os(DEAF).is_some()
}

/// Runs the test `test` of this program alone, in a process that ignores `signal`, as `CHLD`, and fails the test where that one fails.
fn assert_holds_deaf_to(signal: &str, test: &str) {
    let ran = Command::new(Path::new(STAND_INS).join("deaf"))
        .arg(signal)
        .arg(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture", "--test-threads=1"])
        .env(DEAF, signal)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(ran.status.success() && said.contains("1 passed"), "{ran:?}");
}

/// How an attempt ended is known, though its runner ignores the ends of its children.
///
/// Scenario: a runner in a process that was started to ignore `SIGCHLD` starts an attempt whose program exits with 0. Linux keeps nothing of a child of such a process once it ended; macOS does.
///
/// Expected behavior:
/// - on Linux alone, that process cannot ask how a child of its own ended;
/// - on both, the attempt's program is said to have exited with 0, and the attempt ended, and is not lost.
#[test]
fn an_attempt_of_a_runner_that_ignores_the_ends_of_its_children_is_read_as_ended() {
    if !deaf() {
        let test = "launched::signals::an_attempt_of_a_runner_that_ignores_the_ends_of_its_children_is_read_as_ended";
        assert_holds_deaf_to("CHLD", test);
        return;
    }
    let own = Command::new("true").status();
    let pool = OnThisMachine::new("unheard-ends", "0", NEVER);
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.gone(attempt(1));

    let process = pool.launcher().process(attempt(1));
    let listed = pool.launcher().held();

    assert_eq!(own.is_err(), cfg!(target_os = "linux"), "{own:?}");
    assert_eq!(process, Ok(Some(Process::Ended(Ending::Exited(0)))));
    assert_eq!(listed, Ok(vec![held(attempt(1), Standing::Ended)]));
}

/// The signal that ended an attempt's program is known, whether it has a name or none.
///
/// Scenario: attempts whose programs end themselves by the signals 1, 14 and 15, each in a pool of its own; and on Linux, which alone has signals without a name, by two of those, 34 and 64.
///
/// Expected behavior:
/// - each program is said to have been ended by the signal of that number.
#[test]
fn an_end_by_any_signal_is_known_by_its_number() {
    let mut signals = vec![1, 14, 15];
    if cfg!(target_os = "linux") {
        signals.extend([34, 64]);
    }
    for signal in signals {
        let ends = format!("signal-{signal}");
        let pool = OnThisMachine::new(&ends, &ends, NEVER);
        pool.launcher().start(&claim(attempt(1))).unwrap();
        pool.gone(attempt(1));

        let process = pool.launcher().process(attempt(1));

        let ended = Process::Ended(Ending::Signalled(signal));
        assert_eq!(process, Ok(Some(ended)), "signal {signal}");
    }
}

/// Starts an attempt in the pool of the test `test`, whose program ends once it is asked to, removes it, and asserts that the program was asked, and that the removal succeeds, which waits an hour before it ends a program that does not hear.
fn assert_ends_once_asked(test: &str) {
    let pool = OnThisMachine::new(test, "asked", NEVER);
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.settled(attempt(1));

    let removal = pool.launcher().remove(attempt(1));

    assert_eq!(removal, Ok(()));
    assert!(pool.kept(attempt(1), "asked").exists());
}

/// An attempt ends once it is asked to, though its runner blocks the signal that asks.
///
/// Scenario: a runner that blocks `SIGTERM` starts an attempt whose program ends once it is asked to, and removes it.
///
/// Expected behavior:
/// - the removal succeeds, and the program was asked.
#[test]
fn an_attempt_of_a_runner_that_blocks_the_request_to_end_still_ends_once_asked() {
    SigSet::from(Signal::SIGTERM).thread_block().unwrap();

    assert_ends_once_asked("blocked-request");
}

/// An attempt ends once it is asked to, though its runner ignores the signal that asks.
///
/// Scenario: a runner in a process that was started to ignore `SIGTERM` starts an attempt whose program ends once it is asked to, and removes it.
///
/// Expected behavior:
/// - the removal succeeds, and the program was asked.
#[test]
fn an_attempt_of_a_runner_that_ignores_the_request_to_end_still_ends_once_asked() {
    if deaf() {
        assert_ends_once_asked("ignored-request");
        return;
    }
    let test = "launched::signals::an_attempt_of_a_runner_that_ignores_the_request_to_end_still_ends_once_asked";
    assert_holds_deaf_to("TERM", test);
}
