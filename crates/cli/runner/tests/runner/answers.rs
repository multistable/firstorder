// SPDX-License-Identifier: Apache-2.0
//! What a runner does in a round with the answer to its `claim`: it removes before it starts, starts each claim once, returns what it could not start, and does nothing on an answer that it is to retire or that never came.

use client::Stop;
use firstorder_runner::testing::{Act, Fault, LauncherInMemory, Play, ProgramOfAPool};
use firstorder_runner::{Halt, Outcome, Unanswered, Unremoved, Unstarted, WhyUnstarted};
use wire::Code;
use wire::flow::{ClaimAnswer, Claims, ReturnedLoss};

use crate::made::{attempt, claim, last_time, lists, returns, runner};

/// Returns a program and a launcher whose pool holds card 1's and card 2's attempts, which a call has listed; the launcher's two starts are its first two acts.
pub(crate) fn holding_two() -> (ProgramOfAPool, LauncherInMemory) {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    program.offer(claim(2));
    let _ = runner().round(&program, &launcher, last_time);
    let _ = runner().round(&program, &launcher, last_time);
    (program, launcher)
}

/// What was stopped and what lapsed is removed before any claim is started.
///
/// Scenario: a pool holds card 1's and card 2's attempts; card 1's is stopped, card 2's claim lapses, and card 3's attempt is offered; the runner goes round.
///
/// Expected behavior:
/// - card 1's attempt is removed, then card 2's, and then card 3's is started, and no other;
/// - nothing went wrong, and nothing is returned.
#[test]
fn the_stopped_and_the_lapsed_go_before_the_claims_start() {
    let (program, launcher) = holding_two();
    program.offer(claim(3));
    program.stop(attempt(1));
    program.lapse(attempt(2));

    let outcome = runner().round(&program, &launcher, last_time);

    assert_eq!(outcome, Outcome::default());
    assert_eq!(returns(&program), []);
    assert_eq!(
        launcher.acts()[2..],
        [
            Act::Removed(attempt(1)),
            Act::Removed(attempt(2)),
            Act::Started(claim(3)),
        ]
    );
}

/// Where an attempt cannot be removed, the others are removed and nothing is started, until a later round removes it.
///
/// Scenario: a pool holds card 1's and card 2's attempts; both are stopped, card 3's is offered, and card 1's cannot be removed; the runner goes round; then card 1's can be, and it goes round again.
///
/// Expected behavior:
/// - the first round says that card 1's attempt could not be removed, and why; card 2's was removed, and card 3's was not started;
/// - after the second, card 1's attempt was removed and card 3's started, in that order, since it was handed out again.
#[test]
fn a_removal_that_fails_starts_nothing_until_it_is_done() {
    let (program, launcher) = holding_two();
    program.offer(claim(3));
    program.stop(attempt(1));
    program.stop(attempt(2));
    launcher.fail_at(vec![Fault::Removing(attempt(1))]);

    let failed = runner().round(&program, &launcher, last_time);
    let after_the_first = launcher.acts().len();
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
    assert_eq!(after_the_first, 3);
    assert_eq!(done, Outcome::default());
    assert_eq!(
        launcher.acts()[2..],
        [
            Act::Removed(attempt(2)),
            Act::Removed(attempt(1)),
            Act::Started(claim(3)),
        ]
    );
}

/// Where a lapsed attempt cannot be removed, nothing is started, as where a stopped one cannot.
///
/// Scenario: a pool holds card 1's and card 2's attempts; card 1's claim lapses, card 3's attempt is offered, and card 1's cannot be removed; the runner goes round.
///
/// Expected behavior:
/// - the outcome says that card 1's attempt could not be removed, and why;
/// - nothing was removed, and card 3's attempt was not started.
#[test]
fn a_lapsed_attempt_that_cannot_be_removed_starts_nothing() {
    let (program, launcher) = holding_two();
    program.offer(claim(3));
    program.lapse(attempt(1));
    launcher.fail_at(vec![Fault::Removing(attempt(1))]);

    let outcome = runner().round(&program, &launcher, last_time);

    assert_eq!(
        outcome,
        Outcome {
            unremoved: vec![Unremoved {
                attempt: attempt(1),
                why: Fault::Removing(attempt(1)).failure(),
            }],
            ..Outcome::default()
        }
    );
    assert_eq!(launcher.acts()[2..], []);
}

/// A runner that is not its pool's active one is told to retire, and starts and removes nothing: what runs is left to the pool's next active runner.
///
/// Scenario: the program's active runner is `runner-2`; card 2's attempt is offered to the pool, which holds card 1's; `runner-1` goes round.
///
/// Expected behavior:
/// - the outcome is to retire;
/// - nothing was started and nothing removed.
#[test]
fn an_answer_of_retire_starts_and_removes_nothing() {
    let program = ProgramOfAPool::new("runner-2".parse().unwrap());
    let launcher = LauncherInMemory::holding(vec![attempt(1)]);
    program.offer(claim(2));

    let outcome = runner().round(&program, &launcher, last_time);

    assert_eq!(
        outcome,
        Outcome {
            halted: Some(Halt::Retire),
            ..Outcome::default()
        }
    );
    assert_eq!(launcher.acts(), []);
}

/// A claim whose answer was lost is started once, when it is handed out again.
///
/// Scenario: card 1's attempt is offered, and the answer to the runner's first call, by which the pool claimed it, is lost; the runner goes round twice more.
///
/// Expected behavior:
/// - the first round halts, away, and starts nothing;
/// - the second is handed card 1's attempt and starts it, and the third starts nothing more;
/// - the calls say that the pool holds nothing, nothing, and card 1's attempt.
#[test]
fn a_claim_whose_answer_was_lost_is_started_once_when_it_is_handed_out_again() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    program.play(vec![Play::LoseTheAnswer]);

    let lost = runner().round(&program, &launcher, last_time);
    let after_the_loss = launcher.acts();
    let _ = runner().round(&program, &launcher, last_time);
    let _ = runner().round(&program, &launcher, last_time);

    assert_eq!(lost.halted, Some(Halt::Unanswered(Unanswered::Away)));
    assert_eq!(after_the_loss, []);
    assert_eq!(launcher.acts(), [Act::Started(claim(1))]);
    assert_eq!(
        lists(&program),
        [Some(vec![]), Some(vec![]), Some(vec![attempt(1)])]
    );
}

/// A claim that is answered twice is started once.
///
/// Scenario: the calls of two rounds in a row are answered with the same claim, of card 1's attempt.
///
/// Expected behavior:
/// - nothing goes wrong in either;
/// - card 1's attempt is started once.
#[test]
fn a_claim_answered_twice_is_started_once() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    let answer = ClaimAnswer::Claims(Claims {
        claims: vec![claim(1)],
        stopped: Vec::new(),
        lapsed: Vec::new(),
    });
    program.play(vec![
        Play::Return(Ok(answer.clone())),
        Play::Return(Ok(answer)),
    ]);

    let outcomes = [(); 2].map(|()| runner().round(&program, &launcher, last_time));

    assert_eq!(outcomes, [Outcome::default(), Outcome::default()]);
    assert_eq!(launcher.acts(), [Act::Started(claim(1))]);
}

/// A call that is refused is handed back with the program's refusal and its fix, whole, and one that is lost as away; neither starts or removes anything.
///
/// Scenario: a pool holds card 1's and card 2's attempts, card 1's is stopped, and card 3's is offered; the runner's next call is refused as invalid, and the one after it is lost.
///
/// Expected behavior:
/// - the first outcome holds the refusal and its fix as the program gave them, and the second is away;
/// - nothing was started and nothing removed.
#[test]
fn a_call_that_is_refused_or_lost_changes_nothing() {
    let (program, launcher) = holding_two();
    program.offer(claim(3));
    program.stop(attempt(1));
    let refused = Unanswered::Refused(Box::new(Stop::new(
        Code::Invalid,
        "The program does not take this release.",
        "Run a later release.",
    )));
    program.play(vec![
        Play::Return(Err(refused.clone())),
        Play::Return(Err(Unanswered::Away)),
    ]);

    let outcomes = [(); 2].map(|()| runner().round(&program, &launcher, last_time));

    assert_eq!(
        outcomes,
        [refused, Unanswered::Away].map(|why| Outcome {
            halted: Some(Halt::Unanswered(why)),
            ..Outcome::default()
        })
    );
    assert_eq!(launcher.acts().len(), 2);
}

/// An attempt that the launcher cannot start is returned as never started, and the others start.
///
/// Scenario: card 1's and card 2's attempts are offered, and card 1's cannot be started; the runner goes round, and then again.
///
/// Expected behavior:
/// - the first round says that card 1's attempt was not started, with the launcher's reason, and returns it as never started;
/// - card 2's is started;
/// - the second round is handed nothing, and returns nothing.
#[test]
fn an_attempt_that_cannot_be_started_is_returned_as_never_started() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    program.offer(claim(2));
    launcher.fail_at(vec![Fault::Starting(attempt(1))]);

    let outcomes = [(); 2].map(|()| runner().round(&program, &launcher, last_time));

    let unstarted = Unstarted {
        attempt: attempt(1),
        why: WhyUnstarted::Failed(Fault::Starting(attempt(1)).failure()),
    };
    assert_eq!(
        outcomes,
        [
            Outcome {
                unstarted: vec![unstarted],
                ..Outcome::default()
            },
            Outcome::default(),
        ]
    );
    assert_eq!(
        returns(&program),
        [(attempt(1), ReturnedLoss::NeverStarted)]
    );
    assert_eq!(launcher.acts(), [Act::Started(claim(2))]);
}

/// Two cards whose turns bear the same numbers are two attempts: to remove one leaves the other.
///
/// Scenario: a pool holds the first attempts of card 1's and card 2's first turns, and card 1's is stopped; the runner goes round twice.
///
/// Expected behavior:
/// - each of the two was started, and card 1's alone is removed;
/// - the last call says that the pool holds card 2's.
#[test]
fn two_cards_whose_turns_bear_the_same_numbers_are_two_attempts() {
    let (program, launcher) = holding_two();
    program.stop(attempt(1));

    let _ = runner().round(&program, &launcher, last_time);
    let _ = runner().round(&program, &launcher, last_time);

    assert_eq!(
        launcher.acts(),
        [
            Act::Started(claim(1)),
            Act::Started(claim(2)),
            Act::Removed(attempt(1)),
        ]
    );
    assert_eq!(lists(&program).pop(), Some(Some(vec![attempt(2)])));
}
