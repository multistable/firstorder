// SPDX-License-Identifier: Apache-2.0
//! A call that a runner gave up, and that the program acts on after a later one: the attempt that the program then no longer has is removed before the next of its turn is started.

use firstorder_runner::testing::{Act, Fault, LauncherInMemory, Play, ProgramOfAPool};
use firstorder_runner::{Outcome, Unremoved, suite};
use wire::flow::{AttemptRef, ReturnedLoss};

use crate::made::{attempt, claim, last_time, lists, returns, runner};

/// Returns the attempt of card 1's first turn that comes after its first.
fn next() -> AttemptRef {
    AttemptRef {
        attempt: attempt(1).attempt.next(),
        ..attempt(1)
    }
}

/// Has the program act on the call that it had yet to act on, by which card 1's attempt is gone, and offer the next of its turn, as it does then.
fn acts_late(program: &ProgramOfAPool) {
    program.act_late(0);
    assert!(program.gone(attempt(1)));
    program.offer(suite::claim(next()));
}

/// A `return` that the program acts on late never leaves two attempts of one turn at work.
///
/// Scenario: card 1's attempt is offered, and cannot be started; the runner goes round, and nothing answers the return of it; then it can be started, and is handed out again, and the runner goes round and starts it. Now the program acts on that return, takes the attempt for gone, and offers the next of its turn; the runner goes round.
///
/// Expected behavior:
/// - card 1's first attempt is started, then removed, and only then is the second started;
/// - the last call names the first attempt, and it was returned once.
#[test]
fn a_return_acted_on_late_never_runs_two_attempts_of_one_turn() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    launcher.fail_at(vec![Fault::Starting(attempt(1))]);
    program.play(vec![Play::Answer, Play::ActLate]);
    let _ = runner().round(&program, &launcher, last_time);
    launcher.fail_at(Vec::new());
    let _ = runner().round(&program, &launcher, last_time);

    acts_late(&program);
    let outcome = runner().round(&program, &launcher, last_time);

    assert_eq!(outcome, Outcome::default());
    assert_eq!(
        launcher.acts(),
        [
            Act::Started(claim(1)),
            Act::Removed(attempt(1)),
            Act::Started(suite::claim(next())),
        ]
    );
    assert_eq!(lists(&program).pop(), Some(Some(vec![attempt(1)])));
    assert_eq!(
        returns(&program),
        [(attempt(1), ReturnedLoss::NeverStarted)]
    );
}

/// A `claim` that the program acts on late never leaves two attempts of one turn at work, and where the first cannot be removed the second waits.
///
/// Scenario: nothing answers a runner's first `claim`, by which its pool holds nothing; the runner goes round twice more, is handed card 1's attempt, starts it and names it. Now the program acts on the first call, takes the attempt for gone, since that call does not name it, and offers the next of its turn; the runner goes round while card 1's attempt cannot be removed, and again once it can.
///
/// Expected behavior:
/// - the round that cannot remove the first attempt says so, and starts nothing;
/// - the one after it removes the first attempt, and then starts the second.
#[test]
fn a_claim_acted_on_late_never_runs_two_attempts_of_one_turn() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    program.play(vec![Play::ActLate]);
    for _ in 0..3 {
        let _ = runner().round(&program, &launcher, last_time);
    }

    acts_late(&program);
    launcher.fail_at(vec![Fault::Removing(attempt(1))]);
    let failed = runner().round(&program, &launcher, last_time);
    let done_failed = launcher.acts();
    launcher.fail_at(Vec::new());
    let done = runner().round(&program, &launcher, last_time);

    assert_eq!(
        failed,
        Outcome {
            unremoved: vec![Unremoved {
                attempt: attempt(1),
                why: Fault::Removing(attempt(1)).failure(),
            }],
            ..Outcome::default()
        }
    );
    assert_eq!(done_failed, [Act::Started(claim(1))]);
    assert_eq!(done, Outcome::default());
    assert_eq!(
        launcher.acts()[1..],
        [Act::Removed(attempt(1)), Act::Started(suite::claim(next())),]
    );
}
