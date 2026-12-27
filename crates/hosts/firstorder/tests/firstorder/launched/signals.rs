// SPDX-License-Identifier: Apache-2.0
//! What signals do to an attempt on a machine: that nothing which the runner does with its own reaches the attempt.
//!
//! A program ignores from its first moment what it was started to ignore, and no safe call has a program ignore a signal later. So a test of a runner that ignores one runs twice: once as the test runner starts it, and once as it starts itself again by `stand-in/deaf`, the same test alone, in a process that ignores the signal, where it does what it says.

use std::path::Path;
use std::process::Command;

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
