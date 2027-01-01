// SPDX-License-Identifier: Apache-2.0
//! What a round does with an attempt that ended by itself: it returns one that was lost, and removes each only once the program knows of it.

use client::Stop;
use firstorder_runner::testing::{Act, Fault, LauncherInMemory, Play, ProgramOfAPool};
use firstorder_runner::{Halt, Outcome, PoolCall, Unanswered, Unremoved, Unstarted};
use wire::flow::{ReturnedLoss, WhyNeverStarted};

use crate::answers::holding_two;
use crate::made::{attempt, claim, last_time, lists, returns, runner};

/// Returns what a round came to that failed to remove card 1's attempt, and did all else.
fn could_not_remove() -> Outcome {
    Outcome {
        unremoved: vec![Unremoved {
            attempt: attempt(1),
            why: Fault::Removing(attempt(1)).failure(),
        }],
        ..Outcome::default()
    }
}

/// Returns what a round came to that halted at `call`, which nothing answered.
fn away(call: PoolCall) -> Outcome {
    Outcome {
        halted: Some(Halt::Unanswered(call, Unanswered::Away)),
        ..Outcome::default()
    }
}

/// Returns the play by which the program meets a fault of its own.
fn a_bug() -> Play {
    Play::Return(Err(Unanswered::Refused(Box::new(Stop::bug("It broke.")))))
}

/// An attempt that was lost is returned as it was lost, and removed once its return was taken, and never before.
///
/// Scenario: a pool holds card 1's and card 2's attempts, and card 1's crashes; the runner goes round three times: the return is lost on its way, then its answer is, and then it is answered.
///
/// Expected behavior:
/// - the first two rounds halt, away, with no `claim` made, and nothing is removed;
/// - the third removes card 1's attempt, and its `claim` names card 2's alone;
/// - each of the three returned card 1's attempt, crashed, and no other.
#[test]
fn a_lost_attempt_is_removed_only_once_its_return_was_taken() {
    let (program, launcher) = holding_two();
    launcher.lose(attempt(1), ReturnedLoss::Crashed);
    let claims_before = lists(&program).len();
    program.play(vec![
        Play::Return(Err(Unanswered::Away)),
        Play::LoseTheAnswer,
    ]);

    let unheard = [(); 2].map(|()| runner().round(&program, &launcher, last_time));
    let done_unheard = launcher.acts()[2..].to_vec();
    let claims_unheard = lists(&program).len();
    let heard = runner().round(&program, &launcher, last_time);

    assert_eq!(unheard, [PoolCall::Return; 2].map(away));
    assert_eq!(done_unheard, []);
    assert_eq!(claims_unheard, claims_before);
    assert_eq!(heard, Outcome::default());
    assert_eq!(launcher.acts()[2..], [Act::Removed(attempt(1))]);
    assert_eq!(lists(&program)[claims_before..], [Some(vec![attempt(2)])]);
    assert_eq!(returns(&program), [(attempt(1), ReturnedLoss::Crashed); 3]);
}

/// A return that the program answers with a fault of its own stops nothing else, though it lasts: the round goes on to its `claim`, which names the attempt, and the attempt is held until its return is taken.
///
/// Scenario: a pool holds card 1's and card 2's attempts, and both crash; card 3's attempt is offered, and card 4's, which cannot be started. The program answers each return of card 1's with a `bug`, and, in the second round, that of card 4's too. The runner goes round twice, and then once more, where the program meets no fault.
///
/// Expected behavior:
/// - the first round returns card 1's attempt and card 2's, removes card 2's alone, and names card 1's in its `claim` and as one that it could not hand back; it starts card 3's;
/// - card 4's, whose return met the fault, is one that it could not hand back too;
/// - the next round meets the fault again, and goes on all the same;
/// - the last removes card 1's.
#[test]
fn a_return_that_fails_for_good_stops_no_claim() {
    let (program, launcher) = holding_two();
    launcher.lose(attempt(1), ReturnedLoss::Crashed);
    launcher.lose(attempt(2), ReturnedLoss::Crashed);
    program.offer(claim(3));
    program.offer(claim(4));
    launcher.fail_at(vec![Fault::Starting(attempt(4))]);
    let claims_before = lists(&program).len();

    program.play(vec![a_bug(), Play::Answer, Play::Answer, a_bug()]);
    let first = runner().round(&program, &launcher, last_time);
    let started = launcher.acts()[2..].to_vec();
    program.play(vec![a_bug()]);
    let second = runner().round(&program, &launcher, last_time);
    let third = runner().round(&program, &launcher, last_time);

    let unstarted = vec![Unstarted {
        attempt: attempt(4),
        why: WhyNeverStarted::LauncherFailed,
    }];
    assert_eq!(
        first,
        Outcome {
            unreturned: vec![attempt(1), attempt(4)],
            unstarted: unstarted.clone(),
            ..Outcome::default()
        }
    );
    assert_eq!(started, [Act::Removed(attempt(2)), Act::Started(claim(3))]);
    assert_eq!(
        second,
        Outcome {
            unreturned: vec![attempt(1)],
            unstarted,
            ..Outcome::default()
        }
    );
    assert_eq!(third, Outcome::default());
    assert_eq!(launcher.acts()[4..], [Act::Removed(attempt(1))]);
    let named = [vec![1], vec![1, 3], vec![3]];
    assert_eq!(
        lists(&program)[claims_before..],
        named.map(|cards| Some(cards.into_iter().map(attempt).collect()))
    );
}

/// A round returns nothing more once a minute of it is over, before its `claim`, and makes that: what was lost waits for the next round, and is named.
///
/// Scenario: a pool holds card 1's and card 2's attempts, and both crash; each removal takes a minute; the runner goes round twice.
///
/// Expected behavior:
/// - the first round returns and removes card 1's alone, and its `claim` names card 2's;
/// - the second returns and removes card 2's;
/// - nothing went wrong in either.
#[test]
fn a_round_returns_nothing_after_a_minute_and_goes_on_to_its_claim() {
    let (program, launcher) = holding_two();
    launcher.lose(attempt(1), ReturnedLoss::Crashed);
    launcher.lose(attempt(2), ReturnedLoss::Crashed);
    let claims_before = lists(&program).len();
    let began = last_time().minus_seconds(3600);
    let now = || began.plus_seconds(60 * u32::try_from(launcher.acts().len()).unwrap());

    let rounds = [(); 2].map(|()| runner().round(&program, &launcher, now));

    assert_eq!(rounds, [Outcome::default(), Outcome::default()]);
    assert_eq!(
        returns(&program),
        [1, 2].map(|card| (attempt(card), ReturnedLoss::Crashed))
    );
    assert_eq!(
        lists(&program)[claims_before..],
        [Some(vec![attempt(2)]), Some(vec![])]
    );
}

/// Each way in which an attempt is lost is returned as the launcher said it.
///
/// Scenario: a pool holds card 1's and card 2's attempts, and card 1's is lost in each of the four ways, each time in a pool of its own; the runner goes round.
///
/// Expected behavior:
/// - each time, card 1's attempt is returned once, as lost in that way, and nothing goes wrong.
#[test]
fn a_lost_attempt_is_returned_as_its_launcher_said_it() {
    for how in [
        ReturnedLoss::NeverStarted,
        ReturnedLoss::Crashed,
        ReturnedLoss::Preempted,
        ReturnedLoss::Unreachable,
    ] {
        let (program, launcher) = holding_two();
        launcher.lose(attempt(1), how);

        let outcome = runner().round(&program, &launcher, last_time);

        assert_eq!(outcome, Outcome::default(), "{how:?}");
        assert_eq!(returns(&program), [(attempt(1), how)]);
    }
}

/// An attempt that ended with no loss is removed once a `claim` that named it was answered, and is never returned: a call that names it tells the program that the pool had it, so that it is not handed out again.
///
/// Scenario: card 1's attempt is offered, handed out and started, and ends well before any call names it; the runner goes round three times: the answer to its first `claim` is lost, and the other two are answered.
///
/// Expected behavior:
/// - the first round halts, away, and removes nothing;
/// - the second removes card 1's attempt;
/// - the calls after the end name card 1's attempt, name it again, and name nothing;
/// - it was started once, and nothing was returned.
#[test]
fn an_attempt_that_ended_is_removed_only_once_a_call_that_named_it_was_answered() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    let _ = runner().round(&program, &launcher, last_time);
    launcher.end(attempt(1));
    program.play(vec![Play::LoseTheAnswer]);

    let unheard = runner().round(&program, &launcher, last_time);
    let done_unheard = launcher.acts();
    let heard = runner().round(&program, &launcher, last_time);
    let done_heard = launcher.acts();
    let _ = runner().round(&program, &launcher, last_time);

    assert_eq!(unheard, away(PoolCall::Claim));
    assert_eq!(done_unheard, [Act::Started(claim(1))]);
    assert_eq!(heard, Outcome::default());
    assert_eq!(
        done_heard,
        [Act::Started(claim(1)), Act::Removed(attempt(1))]
    );
    assert_eq!(launcher.acts(), done_heard);
    assert_eq!(
        lists(&program)[1..],
        [Some(vec![attempt(1)]), Some(vec![attempt(1)]), Some(vec![])]
    );
    assert_eq!(returns(&program), []);
}

/// An attempt that ended and cannot be removed holds nothing back, since nothing of it runs: the claims of the same answer start, and it is named and removed later.
///
/// Scenario: a pool holds card 1's and card 2's attempts; card 1's ends, once well and once crashed, each time in a pool of its own, and cannot be removed; card 3's is offered; the runner goes round; then card 1's can be removed, and it goes round again.
///
/// Expected behavior:
/// - each time, the first round says that card 1's attempt could not be removed, and why, and starts card 3's;
/// - its `claim` names card 1's attempt, as every attempt that the pool holds;
/// - the second round removes card 1's attempt.
#[test]
fn an_attempt_that_ended_and_cannot_be_removed_holds_no_claim_back() {
    for lost in [None, Some(ReturnedLoss::Crashed)] {
        let (program, launcher) = holding_two();
        match lost {
            None => launcher.end(attempt(1)),
            Some(how) => launcher.lose(attempt(1), how),
        }
        program.offer(claim(3));
        launcher.fail_at(vec![Fault::Removing(attempt(1))]);

        let failed = runner().round(&program, &launcher, last_time);
        launcher.fail_at(Vec::new());
        let done = runner().round(&program, &launcher, last_time);

        assert_eq!(failed, could_not_remove(), "{lost:?}");
        assert_eq!(done, Outcome::default(), "{lost:?}");
        assert_eq!(
            launcher.acts()[2..],
            [Act::Started(claim(3)), Act::Removed(attempt(1))],
            "{lost:?}"
        );
        assert_eq!(
            lists(&program)[2],
            Some(vec![attempt(1), attempt(2)]),
            "{lost:?}"
        );
    }
}

/// An attempt that ended and that the answer says was stopped, or that its claim lapsed, is removed once, and holds no claim back where it cannot be, since nothing of it runs.
///
/// Scenario: a pool holds card 1's and card 2's attempts, and both end well; card 1's is stopped and card 2's claim lapses, and neither can be removed; card 3's is offered; the runner goes round.
///
/// Expected behavior:
/// - each of the two could not be removed, and each is said once;
/// - card 3's attempt is started.
#[test]
fn an_attempt_that_ended_and_was_stopped_is_removed_once_and_holds_no_claim_back() {
    let (program, launcher) = holding_two();
    launcher.end(attempt(1));
    launcher.end(attempt(2));
    program.stop(attempt(1));
    program.lapse(attempt(2));
    program.offer(claim(3));
    launcher.fail_at([1, 2].map(|card| Fault::Removing(attempt(card))).to_vec());

    let outcome = runner().round(&program, &launcher, last_time);

    assert_eq!(
        outcome.unremoved,
        [1, 2].map(|card| Unremoved {
            attempt: attempt(card),
            why: Fault::Removing(attempt(card)).failure(),
        })
    );
    assert_eq!(launcher.acts()[2..], [Act::Started(claim(3))]);
}
