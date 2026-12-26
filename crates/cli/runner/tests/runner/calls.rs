// SPDX-License-Identifier: Apache-2.0
//! What a runner's `claim` says: who calls, and what its pool holds, read again for each call.

use firstorder_runner::testing::{Fault, LauncherInMemory, ProgramOfAPool};
use firstorder_runner::{LauncherFailure, Next, Outcome};
use wire::flow::{AttemptRef, ClaimCall};

use crate::made::{attempt, claim, last_time, runner};

/// Returns the call of the tests' runner that says `attempts`.
fn saying(attempts: Option<Vec<AttemptRef>>) -> ClaimCall {
    ClaimCall {
        runner: "runner-1".parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: "1a2b3c4".parse().unwrap(),
        attempts,
        wait_s: runner().waits,
    }
}

/// Every call names its runner, its version and its build, and says every attempt that the pool holds.
///
/// Scenario: a runner whose pool holds nothing makes a call, is handed card 1's attempt and starts it, and makes a second call.
///
/// Expected behavior:
/// - each call names `runner-1`, `1.2.3` and `1a2b3c4`, and waits for 30 seconds;
/// - the first says that the pool holds nothing, by an empty list, and the second that it holds card 1's attempt.
#[test]
fn every_call_names_its_runner_version_and_build_and_says_what_the_pool_holds() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));

    for _ in 0..2 {
        let outcome = runner().claim(&program, &launcher, last_time);

        assert_eq!(
            outcome,
            Outcome {
                unlisted: None,
                next: Next::Acted(Vec::new()),
            }
        );
    }

    assert_eq!(
        program.calls(),
        [saying(Some(Vec::new())), saying(Some(vec![attempt(1)]))]
    );
}

/// A pool whose attempts could not all be read is said to be unread, and never empty, so that nothing that runs is taken for gone.
///
/// Scenario: a runner whose pool holds card 1's attempt, which the program knows to be there, cannot read what its pool holds, and makes a call.
///
/// Expected behavior:
/// - the call leaves out its list;
/// - the outcome says why, in the launcher's words;
/// - once the pool can be read again, the next call lists card 1's attempt, and nothing was started twice.
#[test]
fn a_pool_not_read_whole_sends_no_list() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    let _ = runner().claim(&program, &launcher, last_time);
    launcher.fail_at(vec![Fault::Reading]);

    let unread = runner().claim(&program, &launcher, last_time);
    launcher.fail_at(Vec::new());
    let _ = runner().claim(&program, &launcher, last_time);

    assert_eq!(
        unread,
        Outcome {
            unlisted: Some(LauncherFailure::new("The test says so: Reading".to_owned())),
            next: Next::Acted(Vec::new()),
        }
    );
    assert_eq!(
        program.calls()[1..],
        [saying(None), saying(Some(vec![attempt(1)]))]
    );
    assert_eq!(launcher.acts().len(), 1);
}

/// A runner keeps nothing between two calls: another one, on the same pool, makes the same next call.
///
/// Scenario: a runner is handed card 1's attempt and starts it, and calls again; then a new runner, which never called, calls for the same pool.
///
/// Expected behavior:
/// - the new runner's call is the old one's last, to the letter;
/// - card 1's attempt was started once.
#[test]
fn a_new_runner_on_the_same_pool_makes_the_same_next_call() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    let old = runner();
    let _ = old.claim(&program, &launcher, last_time);
    let _ = old.claim(&program, &launcher, last_time);

    let _ = runner().claim(&program, &launcher, last_time);

    let calls = program.calls();
    assert_eq!(calls[2], calls[1]);
    assert_eq!(calls[2], saying(Some(vec![attempt(1)])));
    assert_eq!(launcher.acts().len(), 1);
}
