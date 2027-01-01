// SPDX-License-Identifier: Apache-2.0
//! What a runner does in a round with the answer to its `claim`: it removes before it starts, starts each claim once, returns what it could not start, and does nothing on an answer that it is to retire or that never came.

use std::cell::Cell;

use client::Stop;
use firstorder_runner::testing::{Act, Fault, LauncherInMemory, Play, ProgramOfAPool};
use firstorder_runner::{Halt, Outcome, PoolCall, Unanswered, Unremoved, Unstarted, suite};
use wire::Code;
use wire::flow::{AttemptRef, ClaimAnswer, Claims, HandedClaim, ReturnedLoss, WhyNeverStarted};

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

/// Returns the claim of the first attempt of `card`'s second turn, which goes on where the first turn was stopped.
pub(crate) fn claim_of_the_next(card: u128) -> HandedClaim {
    let first = attempt(card);
    suite::claim(AttemptRef {
        turn: first.turn.next(),
        ..first
    })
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

/// Where an attempt cannot be removed, a claim of its own card is not started until a later round removes it, and every other claim is: what still runs may be of a turn that the card's next claim goes on with, and of no other card's.
///
/// Scenario: a pool holds card 1's and card 2's attempts; both are stopped, the attempts of card 1's and card 2's next turns and of card 3 are offered, and card 1's cannot be removed; the runner goes round; then card 1's can be, and it goes round again.
///
/// Expected behavior:
/// - the first round says that card 1's attempt could not be removed, and why; card 2's was removed, and its next and card 3's were started; card 1's next was not, and was not returned, so that it is handed out again;
/// - after the second, card 1's attempt was removed and its next started, in that order.
#[test]
fn a_removal_that_fails_holds_back_the_claims_of_its_own_card_alone() {
    let (program, launcher) = holding_two();
    for next in [claim_of_the_next(1), claim_of_the_next(2), claim(3)] {
        program.offer(next);
    }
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
    assert_eq!(after_the_first, 5);
    assert_eq!(done, Outcome::default());
    assert_eq!(returns(&program), []);
    assert_eq!(
        launcher.acts()[2..],
        [
            Act::Removed(attempt(2)),
            Act::Started(claim_of_the_next(2)),
            Act::Started(claim(3)),
            Act::Removed(attempt(1)),
            Act::Started(claim_of_the_next(1)),
        ]
    );
}

/// Where a lapsed attempt cannot be removed, a claim of its card is not started, as where a stopped one cannot.
///
/// Scenario: a pool holds card 1's and card 2's attempts; card 1's claim lapses, the attempts of card 1's next turn and of card 3 are offered, and card 1's cannot be removed; the runner goes round.
///
/// Expected behavior:
/// - the outcome says that card 1's attempt could not be removed, and why;
/// - nothing was removed, card 1's next was not started, and card 3's was.
#[test]
fn a_lapsed_attempt_that_cannot_be_removed_holds_back_the_claims_of_its_own_card_alone() {
    let (program, launcher) = holding_two();
    program.offer(claim_of_the_next(1));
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
    assert_eq!(launcher.acts()[2..], [Act::Started(claim(3))]);
}

/// A round begins nothing once a minute of it is over, after its `claim`, so that a place that is slow holds no round for long: what is left waits for the next one, and is not handed back, since nothing is known against it.
///
/// Scenario: a pool holds card 1's and card 2's attempts, both stopped; the attempts of card 1's and card 2's next turns and of cards 3 and 4 are offered; and each removal and each start takes 25 seconds. The runner goes round, and then again.
///
/// Expected behavior:
/// - the first round removes the two, starts the next of card 1, at 50 seconds, and begins nothing at 75;
/// - the second starts the other three;
/// - nothing went wrong in either, and nothing is returned.
#[test]
fn a_round_begins_nothing_after_a_minute_and_hands_back_nothing_for_it() {
    let (program, launcher) = holding_two();
    for next in [
        claim_of_the_next(1),
        claim_of_the_next(2),
        claim(3),
        claim(4),
    ] {
        program.offer(next);
    }
    program.stop(attempt(1));
    program.stop(attempt(2));
    let began = last_time().minus_seconds(3600);
    let now = || began.plus_seconds(25 * u32::try_from(launcher.acts().len()).unwrap());

    let first = runner().round(&program, &launcher, now);
    let after_the_first = launcher.acts()[2..].to_vec();
    let second = runner().round(&program, &launcher, now);

    assert_eq!([first, second], [Outcome::default(), Outcome::default()]);
    assert_eq!(returns(&program), []);
    assert_eq!(
        after_the_first,
        [
            Act::Removed(attempt(1)),
            Act::Removed(attempt(2)),
            Act::Started(claim_of_the_next(1)),
        ]
    );
    assert_eq!(
        launcher.acts()[5..],
        [claim_of_the_next(2), claim(3), claim(4)].map(Act::Started)
    );
}

/// A round returns nothing more once a minute of it is over, after its `claim`: a claim that was not started is then handed out again, and returned by a later round.
///
/// Scenario: card 1's and card 2's attempts are offered, and neither can be started; each return takes a minute. The runner goes round twice.
///
/// Expected behavior:
/// - the first round says of both that they were not started, and returns card 1's alone;
/// - the second is handed card 2's again, and returns it.
#[test]
fn a_round_returns_nothing_a_minute_after_its_claim() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    program.offer(claim(2));
    launcher.fail_at([1, 2].map(|card| Fault::Starting(attempt(card))).to_vec());
    let began = last_time().minus_seconds(3600);
    let now = || began.plus_seconds(60 * u32::try_from(returns(&program).len()).unwrap());

    let first = runner().round(&program, &launcher, now);
    let returned = returns(&program);
    let second = runner().round(&program, &launcher, now);

    let unstarted = |cards: &[u128]| Outcome {
        unstarted: cards
            .iter()
            .map(|card| Unstarted {
                attempt: attempt(*card),
                why: WhyNeverStarted::LauncherFailed,
            })
            .collect(),
        ..Outcome::default()
    };
    let never_started = |card| (attempt(card), ReturnedLoss::NeverStarted);
    assert_eq!(first, unstarted(&[1, 2]));
    assert_eq!(returned, [never_started(1)]);
    assert_eq!(second, unstarted(&[2]));
    assert_eq!(returns(&program), [1, 2].map(never_started));
}

/// Where the time is over before what was stopped could be removed, a claim of its card is not started.
///
/// Scenario: a pool holds card 1's attempt, which is stopped, and card 2's; the attempt of card 1's next turn is offered; and each time that the runner asks the clock, a minute has gone by.
///
/// Expected behavior:
/// - nothing is removed and nothing started.
#[test]
fn what_there_was_no_time_to_remove_holds_back_its_card() {
    let (program, launcher) = holding_two();
    program.offer(claim_of_the_next(1));
    program.stop(attempt(1));
    let asked = Cell::new(0);
    let now = || {
        asked.set(asked.get() + 1);
        last_time()
            .minus_seconds(3600)
            .plus_seconds(60 * asked.get())
    };

    let outcome = runner().round(&program, &launcher, now);

    assert_eq!(outcome, Outcome::default());
    assert_eq!(launcher.acts()[2..], []);
}

/// A removal that was not asked for in time is not one that went well, so the claim of its card waits even where the clock is set back then and there is time to start others.
///
/// Scenario: a pool holds card 1's attempt, which is stopped, and card 2's; the attempts of card 1's next turn and of card 3 are offered; and the runner's clock is a minute ahead every other time that it is asked, as when it is to remove.
///
/// Expected behavior:
/// - nothing is removed, and card 3's attempt is started alone;
/// - nothing went wrong.
#[test]
fn what_was_not_asked_to_go_holds_back_its_card_where_the_clock_is_set_back() {
    let (program, launcher) = holding_two();
    program.offer(claim_of_the_next(1));
    program.offer(claim(3));
    program.stop(attempt(1));
    let asked = Cell::new(0);
    let now = || {
        asked.set(asked.get() + 1);
        last_time()
            .minus_seconds(3600)
            .plus_seconds(60 * (asked.get() % 2))
    };

    let outcome = runner().round(&program, &launcher, now);

    assert_eq!(launcher.acts()[2..], [Act::Started(claim(3))]);
    assert_eq!(outcome, Outcome::default());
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

    let away = Halt::Unanswered(PoolCall::Claim, Unanswered::Away);
    assert_eq!(lost.halted, Some(away));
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
            halted: Some(Halt::Unanswered(PoolCall::Claim, why)),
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
/// - the first round says that card 1's attempt was not started, since the launcher failed, and returns it as never started;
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
        why: WhyNeverStarted::LauncherFailed,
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
