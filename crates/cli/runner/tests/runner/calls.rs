// SPDX-License-Identifier: Apache-2.0
//! What a runner's `claim` says: who calls, and what its pool holds, read again for each call.

use firstorder_runner::Outcome;
use firstorder_runner::testing::{Act, Call, Fault, LauncherInMemory, Play, ProgramOfAPool};
use wire::flow::{AttemptRef, ClaimAnswer, ClaimCall, Claims};

use crate::made::{attempt, claim, last_time, returns, runner};

/// Returns the `claim` of the tests' runner that says `attempts`.
pub(crate) fn saying(attempts: Option<Vec<AttemptRef>>) -> Call {
    Call::Claim(ClaimCall {
        runner: "runner-1".parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: "1a2b3c4".parse().unwrap(),
        attempts,
        wait_s: runner().waits,
    })
}

/// Every `claim` names its runner, its version and its build, and says every attempt that the pool holds.
///
/// Scenario: a runner whose pool holds nothing goes round, is handed card 1's attempt and starts it, and goes round again.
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
        let outcome = runner().round(&program, &launcher, last_time);

        assert_eq!(outcome, Outcome::default());
    }

    assert_eq!(
        program.calls(),
        [saying(Some(Vec::new())), saying(Some(vec![attempt(1)]))]
    );
}

/// A pool whose attempts could not all be read is said to be unread, and never empty, so that nothing that runs is taken for gone.
///
/// Scenario: a runner whose pool holds card 1's attempt, which the program knows to be there, cannot read what its pool holds, and goes round.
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
    let _ = runner().round(&program, &launcher, last_time);
    launcher.fail_at(vec![Fault::Reading]);

    let unread = runner().round(&program, &launcher, last_time);
    launcher.fail_at(Vec::new());
    let _ = runner().round(&program, &launcher, last_time);

    assert_eq!(
        unread,
        Outcome {
            unlisted: Some(Fault::Reading.failure()),
            ..Outcome::default()
        }
    );
    assert_eq!(
        program.calls()[1..],
        [saying(None), saying(Some(vec![attempt(1)]))]
    );
    assert_eq!(launcher.acts().len(), 1);
}

/// Where what the pool holds could not be read, no claim is started, though the answer hands one out, since an attempt that the program no longer has may run there unnamed; it is started once the pool can be read.
///
/// Scenario: card 1's attempt is offered to a runner that cannot read what its pool holds; it goes round, and is answered with the claim of it all the same, which the program is not to hand to such a call; and then it can read its pool, and goes round again.
///
/// Expected behavior:
/// - the first round says why the pool was not read, starts nothing and returns nothing;
/// - the second starts card 1's attempt.
#[test]
fn a_pool_not_read_starts_nothing_until_it_is() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    program.play(vec![Play::Return(Ok(ClaimAnswer::Claims(Claims {
        claims: vec![claim(1)],
        stopped: Vec::new(),
        lapsed: Vec::new(),
    })))]);
    launcher.fail_at(vec![Fault::Reading]);

    let unread = runner().round(&program, &launcher, last_time);
    let done_unread = launcher.acts();
    launcher.fail_at(Vec::new());
    let read = runner().round(&program, &launcher, last_time);

    assert_eq!(
        unread,
        Outcome {
            unlisted: Some(Fault::Reading.failure()),
            ..Outcome::default()
        }
    );
    assert_eq!(done_unread, []);
    assert_eq!(read, Outcome::default());
    assert_eq!(launcher.acts(), [Act::Started(claim(1))]);
    assert_eq!(returns(&program), []);
}

/// A runner keeps nothing from one round to the next: another one, on the same pool, makes the same next call.
///
/// Scenario: a runner is handed card 1's attempt and starts it, and goes round again; then a new runner, which never called, goes round for the same pool.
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
    let _ = old.round(&program, &launcher, last_time);
    let _ = old.round(&program, &launcher, last_time);

    let _ = runner().round(&program, &launcher, last_time);

    let calls = program.calls();
    assert_eq!(calls[2], calls[1]);
    assert_eq!(calls[2], saying(Some(vec![attempt(1)])));
    assert_eq!(launcher.acts().len(), 1);
}
