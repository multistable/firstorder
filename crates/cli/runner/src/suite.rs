// SPDX-License-Identifier: Apache-2.0
//! The suite that every launcher is held to, a stand-in among them: each clause is a function that a launcher's tests call with a pool that holds nothing, and that asserts for them what [`Launcher`] says. [`PoolUnderTest`] is what the tests hand each clause, and says what a clause asks of the place where the pool runs turns.
//!
//! Everything that the trait says is held by a clause, but for three things that the launcher in memory cannot show, since it always knows what it started and how that ended. The tests of the launcher for a machine hold them for that one: that an attempt which went with no word of how it ended is lost, by `an_ending_that_is_no_plain_file_of_the_supervisors_is_silent`; that one stands as one that runs where the launcher cannot read what became of it, by `an_attempt_whose_folder_is_shut_is_held_still`; and that a launcher which does not know whether its start took effect undoes it, or does not say that it failed, by `a_start_whose_answer_is_late_leaves_nothing_running` and `a_start_that_could_not_be_undone_is_held_as_one_that_runs`. Those of the launcher over a cluster hold them for it, each in the same order: `an_attempt_whose_session_failed_crashed`, `an_attempt_runs_until_the_cluster_says_what_became_of_it`, and `a_start_that_nobody_can_tell_of_says_that_it_started` with `a_making_that_is_refused_leaves_nothing`. Two of the clauses are passed otherwise by the launcher in memory than by one of a real place. [`a_launcher_made_anew_knows_what_the_pool_holds`] asks a second launcher over the same pool: the pool in memory is shared by the launchers that stand over it, so the clause shows there that they keep nothing beside it, and shows of a launcher of processes that it asks the place. [`an_attempt_that_is_held_is_held_still_once_a_start_of_it_failed`] makes the start of a held attempt fail, and takes a start that succeeds too: the launcher in memory fails, and one that leaves a held attempt as it is before it comes to what fails has nothing to fail at.

use serde_json::{Value, json};
use wire::Sample;
use wire::board::CardId;
use wire::flow::{
    AttemptNumber, AttemptRef, AttemptToken, HandedClaim, HandedOrder, ReturnedLoss, TurnNumber,
    WorkOrder,
};

use crate::{Launcher, Standing};

/// Something that a clause makes a launcher fail at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Reading every attempt that the pool holds. Where a launcher reads them apart, one by one or a page at a time, at least one is not read while another is, so that there is a part of them that it could return.
    Reading,
    /// Starting this attempt. The start fails as late as the launcher's tests can make it, so that there is something of the attempt that it could leave behind.
    Starting(AttemptRef),
    /// Removing this attempt. The removal fails as late as the launcher's tests can make it, so that there is something of the attempt that it could have taken away already.
    Removing(AttemptRef),
}

/// How a clause has what runs of an attempt end by itself: the two ends that every launcher tells apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// It ends well.
    Well,
    /// It crashes.
    Crashed,
}

/// What a launcher's tests hand each clause: one pool, which holds nothing, with its launcher, and a way to script and to see the place where it runs turns. What [`started`](Self::started), [`started_from`](Self::started_from) and [`runs`](Self::runs) say is read from that place, and never asked of the launcher.
///
/// What a claim starts there runs until it is ended, and does not end at the first request where the place lets it stay, so that a removal that returns too early is seen.
pub trait PoolUnderTest {
    /// The launcher under test.
    type Launcher: Launcher;

    /// Returns the launcher, which runs attempts in this pool.
    fn launcher(&self) -> &Self::Launcher;

    /// Returns a second launcher over this pool, made anew as a runner that starts again makes its own: it is told where the pool runs turns, and nothing of what [`launcher`](Self::launcher) did there.
    fn made_anew(&self) -> Self::Launcher;

    /// Makes the launcher fail at each of `faults`, and at nothing else, from now on.
    fn fail_at(&self, faults: Vec<Fault>);

    /// Lets what runs of `attempt` end by itself, as `how` says, and returns once nothing of it runs.
    fn end(&self, attempt: AttemptRef, how: End);

    /// Returns how many times something was started for `attempt`. It is asked beside [`runs`](Self::runs), since a launcher that ends a first run and starts a second has one that runs and two that were started. Where what was started takes time to begin, the tests wait for it here, so that a second start that has not shown itself yet is counted.
    fn started(&self, attempt: AttemptRef) -> usize;

    /// Returns the work order and the attempt token that what was last started for `attempt` was given, as it was given them, or nothing where nothing was started for it. Where a launcher starts a program, its tests have that program write down what it was given. Where what was started takes time to begin, the tests wait for it here, so that what it was given is read once it is written down.
    fn started_from(&self, attempt: AttemptRef) -> Option<(HandedOrder, AttemptToken)>;

    /// Returns whether anything of `attempt` runs now. Where what was started takes time to begin, the tests wait for it here until it is first seen to run, since a start may return before that; what was seen to run once is waited for no more, so that a removal that returned too early is seen.
    fn runs(&self, attempt: AttemptRef) -> bool;
}

/// An attempt is started from its claim's work order as it came, and from its claim's token.
///
/// Four attempts are started, of which each after the first differs from the first in one alone of its card, its turn and its number, and the work order of each holds a field that this program does not know. What was started for each was given the order and the token of its own claim: written again, they are the text that came, with every field of the order, in its place.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn an_attempt_is_started_from_its_order_as_it_came_and_its_token(pool: &impl PoolUnderTest) {
    let handed = four_attempts()
        .map(|attempt| claim_with(attempt, |order| order["later"] = json!({"b": 1, "a": [2]})));

    for claim in &handed {
        assert_starts_from(pool, claim);
    }

    for claim in handed {
        let attempt = claim.attempt_ref();
        let came = json!([claim.work_order, claim.attempt_token]).to_string();
        let given = pool
            .started_from(attempt)
            .map(|(order, token)| json!([order, token]).to_string());
        assert_eq!(given, Some(came), "what {attempt:?} was started from");
    }
}

/// A claim whose attempt the pool holds already is left as it is, however often it is handed.
///
/// Card 1's claim is started twice; the pool is asked what it holds, as a runner's next call asks it; and, once the attempt is seen to run, the claim is started once more. Each start succeeds; the pool holds the attempt, once, before the last start and after it; one thing was started for it, and it runs.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn a_claim_handed_again_is_started_once(pool: &impl PoolUnderTest) {
    let handed = attempt(1);

    assert_starts(pool, handed);
    assert_starts(pool, handed);
    assert_holds(pool.launcher(), &[handed]);
    // What was started is counted once it began, so another start is one more from here on.
    assert!(pool.runs(handed), "it runs before the last start");
    assert_starts(pool, handed);

    assert_holds(pool.launcher(), &[handed]);
    assert_eq!(pool.started(handed), 1, "times that it was started");
    assert!(pool.runs(handed), "it runs");
}

/// An attempt that ended by itself is held, as one that runs is, until it is removed.
///
/// Card 1's attempt is started, and ends by itself; its claim is started again; and it is removed. The pool holds the attempt once it ended, and once its claim was started again, which succeeds and starts nothing; once it is removed, the pool holds nothing.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn an_attempt_that_ended_is_held_until_its_removal(pool: &impl PoolUnderTest) {
    let ended = attempt(1);
    assert_starts(pool, ended);

    pool.end(ended, End::Well);

    assert_holds(pool.launcher(), &[ended]);
    assert_starts(pool, ended);
    assert_holds(pool.launcher(), &[ended]);
    assert_eq!(pool.started(ended), 1, "times that it was started");
    assert!(!pool.runs(ended), "nothing of it runs");
    assert_removes(pool, ended);
    assert_holds(pool.launcher(), &[]);
}

/// How each attempt stands is told with it: one that runs, one that ended well, and one that crashed.
///
/// Four attempts are started, of which each after the first differs from the first in one alone of its card, its turn and its number; the second ends well, and the third crashes. The first and the fourth are said to run, the second to have ended, and the third to be lost, crashed. The other losses are asked of no launcher, since not every pool can bring them about.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn how_each_attempt_stands_is_told_with_it(pool: &impl PoolUnderTest) {
    let four = four_attempts();
    let [first, well, crashed, fourth] = four;
    for attempt in four {
        assert_starts(pool, attempt);
    }

    pool.end(well, End::Well);
    pool.end(crashed, End::Crashed);

    let mut expected = [
        (first, Standing::Runs),
        (well, Standing::Ended),
        (crashed, Standing::Lost(ReturnedLoss::Crashed)),
        (fourth, Standing::Runs),
    ];
    expected.sort_unstable_by_key(|(attempt, _)| *attempt);
    let told = pool.launcher().held().map(|held| {
        let mut told: Vec<_> = held.iter().map(|one| (one.attempt, one.standing)).collect();
        told.sort_unstable_by_key(|(attempt, _)| *attempt);
        told
    });
    assert_eq!(told, Ok(expected.to_vec()), "how each stands");
}

/// Of an attempt that it did not hold, the pool holds nothing once its start failed, and nothing of it runs, so that the same claim can be started afterwards.
///
/// Card 1's attempt cannot be started, and its claim is started; then it can be, and its claim is started again. The first start fails, the pool holds nothing, and nothing of the attempt runs; the second succeeds, the pool holds the attempt, and it runs.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn a_start_that_failed_holds_nothing_and_can_be_made_again(pool: &impl PoolUnderTest) {
    let failed = attempt(1);
    pool.fail_at(vec![Fault::Starting(failed)]);

    let start = pool.launcher().start(&claim(failed));

    assert!(start.is_err(), "a start that failed says so");
    assert_holds(pool.launcher(), &[]);
    assert!(!pool.runs(failed), "nothing of it runs");
    pool.fail_at(Vec::new());
    assert_starts(pool, failed);
    assert_holds(pool.launcher(), &[failed]);
    assert!(pool.runs(failed), "it runs");
}

/// The list of what the pool holds is every attempt that it holds, or a failure, and never a part of them.
///
/// Four attempts are started, of which each after the first differs from the first in one alone of its card, its turn and its number; then what the pool holds cannot all be read; then it can be again. The pool holds nothing at first, and then the four; where they cannot all be read, the launcher fails, and returns none of them; afterwards, the pool holds the four still.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn the_list_is_every_attempt_held_or_a_failure(pool: &impl PoolUnderTest) {
    let four = four_attempts();
    assert_holds(pool.launcher(), &[]);

    for attempt in four {
        assert_starts(pool, attempt);
    }

    assert_holds(pool.launcher(), &four);
    pool.fail_at(vec![Fault::Reading]);
    let part = pool.launcher().held().ok();
    assert_eq!(part, None, "a list that could not all be read is a failure");
    pool.fail_at(Vec::new());
    assert_holds(pool.launcher(), &four);
}

/// A pool that cannot all be read is never taken for one that holds nothing, nor for one that holds no more than the part that was read: a launcher starts no second run of an attempt that the pool may hold, and does not say of one that still runs that it is removed.
///
/// Four attempts are started, the four with which [`the_list_is_every_attempt_held_or_a_failure`] sees the list fail, so that the fault shows here too, and a launcher that reads them apart reads a part of them. What the pool holds cannot all be read, and the claim of each is started again; each of these starts may fail, and once the pool can be read, it holds the four, each once, one thing was started for each, and each runs. Then each in turn, the last started first, is removed while the pool cannot be read again. Where the removal succeeds, nothing of the attempt runs, and once the pool can be read, it holds the other three alone; the attempt is then started again, so that the next is removed from four too. Where it fails, the pool holds the four still.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn a_pool_that_cannot_be_read_is_not_taken_for_an_empty_one(pool: &impl PoolUnderTest) {
    let four = four_attempts();
    for attempt in four {
        assert_starts(pool, attempt);
    }

    pool.fail_at(vec![Fault::Reading]);
    for attempt in four {
        let _ = pool.launcher().start(&claim(attempt));
    }
    pool.fail_at(Vec::new());

    assert_holds(pool.launcher(), &four);
    for attempt in four {
        let started = pool.started(attempt);
        assert_eq!(started, 1, "times that {attempt:?} was started");
    }
    assert_run(pool, &four);

    for attempt in four.into_iter().rev() {
        pool.fail_at(vec![Fault::Reading]);
        let removal = pool.launcher().remove(attempt);
        let still_runs = pool.runs(attempt);
        pool.fail_at(Vec::new());

        if removal.is_ok() {
            assert!(!still_runs, "{attempt:?} is said to be removed, and runs");
            let others = four.into_iter().filter(|other| *other != attempt);
            assert_holds(pool.launcher(), &others.collect::<Vec<_>>());
            assert_starts(pool, attempt);
        }
        assert_holds(pool.launcher(), &four);
    }
}

/// A removal takes its attempt off the list and leaves the others on it, and an attempt that the pool does not hold is removed already.
///
/// Four attempts are started, of which each after the first differs from the first in one alone of its card, its turn and its number; the first is removed twice, and card 3's, which was never started, once. Each removal succeeds, and after each the pool holds the other three alone, and each of them runs.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn a_removal_takes_an_attempt_off_the_list_and_one_not_held_is_removed_already(
    pool: &impl PoolUnderTest,
) {
    let four = four_attempts();
    let ([removed, others @ ..], never_held) = (four, attempt(3));
    for attempt in four {
        assert_starts(pool, attempt);
    }

    for attempt in [removed, removed, never_held] {
        assert_removes(pool, attempt);

        assert_holds(pool.launcher(), &others);
        assert_run(pool, &others);
    }
}

/// An attempt whose removal failed is held still, until a removal of it succeeds.
///
/// Card 1's attempt is started, and cannot be removed; it is removed; then it can be, and it is removed again. The first removal fails, and the pool holds the attempt; the second succeeds, and the pool holds nothing.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn a_removal_that_failed_leaves_the_attempt_held(pool: &impl PoolUnderTest) {
    let kept = attempt(1);
    assert_starts(pool, kept);
    pool.fail_at(vec![Fault::Removing(kept)]);

    let removal = pool.launcher().remove(kept);

    assert!(removal.is_err(), "a removal that failed says so");
    assert_holds(pool.launcher(), &[kept]);
    pool.fail_at(Vec::new());
    assert_removes(pool, kept);
    assert_holds(pool.launcher(), &[]);
}

/// Once a removal returned, nothing of its attempt runs, and what runs of another attempt runs on.
///
/// Four attempts are started, of which each after the first differs from the first in one alone of its card, its turn and its number, and the first is removed. All four ran before; at the moment that the removal returns, nothing of the first runs, and each of the other three does; and the pool holds those three.
///
/// It claims this of what [`PoolUnderTest::runs`] can see where the pool runs turns, and no more. No test sees the whole of that place: a process that left its attempt's group is not seen, nor is one on a machine that no longer answers.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn nothing_of_an_attempt_runs_once_its_removal_returned(pool: &impl PoolUnderTest) {
    let four = four_attempts();
    let [removed, others @ ..] = four;
    for attempt in four {
        assert_starts(pool, attempt);
    }
    assert_run(pool, &four);

    assert_removes(pool, removed);

    assert!(!pool.runs(removed), "nothing of the removed attempt runs");
    assert_run(pool, &others);
    assert_holds(pool.launcher(), &others);
}

/// What the pool holds is known from the pool alone: a launcher that is made anew over it knows all that another one started there, and the other one knows what the new one removed.
///
/// Four attempts are started, and card 1's first ends by itself; then a second launcher is made over the same pool. It says that the pool holds the four; it starts the claim of each again, which succeeds, and starts nothing; and it removes card 2's attempt, of which nothing runs then. The first launcher says that the pool holds the other three, and two of them run still.
///
/// # Panics
///
/// Where a launcher does otherwise, as an assertion fails.
pub fn a_launcher_made_anew_knows_what_the_pool_holds(pool: &impl PoolUnderTest) {
    let four = four_attempts();
    let [ended, removed, others @ ..] = four;
    for attempt in four {
        assert_starts(pool, attempt);
    }
    pool.end(ended, End::Well);

    let anew = pool.made_anew();

    assert_holds(&anew, &four);
    for attempt in four {
        let start = anew.start(&claim(attempt));
        assert_eq!(start, Ok(()), "the new launcher's start of {attempt:?}");
        let started = pool.started(attempt);
        assert_eq!(started, 1, "times that {attempt:?} was started");
    }
    let removal = anew.remove(removed);
    assert_eq!(removal, Ok(()), "the new launcher's removal");
    assert!(!pool.runs(removed), "nothing of the removed attempt runs");
    assert_run(pool, &others);
    let kept = four.into_iter().filter(|attempt| *attempt != removed);
    assert_holds(pool.launcher(), &kept.collect::<Vec<_>>());
}

/// An attempt that the pool holds is held still, as it was, once its claim was started again and that start failed, where the pool can be read.
///
/// Card 1's attempt runs, and card 2's ended by itself. Neither can be started, and the claim of each is started again, which may fail, or succeed where the launcher leaves it as it is. The pool holds the two then; one thing was started for each; the first runs, and nothing of the second does; and each can be removed.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn an_attempt_that_is_held_is_held_still_once_a_start_of_it_failed(pool: &impl PoolUnderTest) {
    let (runs, ended) = (attempt(1), attempt(2));
    for attempt in [runs, ended] {
        assert_starts(pool, attempt);
    }
    pool.end(ended, End::Well);
    pool.fail_at(vec![Fault::Starting(runs), Fault::Starting(ended)]);

    for attempt in [runs, ended] {
        let _ = pool.launcher().start(&claim(attempt));
    }

    assert_holds(pool.launcher(), &[runs, ended]);
    pool.fail_at(Vec::new());
    assert_holds(pool.launcher(), &[runs, ended]);
    for attempt in [runs, ended] {
        let started = pool.started(attempt);
        assert_eq!(started, 1, "times that {attempt:?} was started");
    }
    assert!(pool.runs(runs), "the one that ran runs");
    assert!(!pool.runs(ended), "nothing of the one that ended runs");
    for attempt in [runs, ended] {
        assert_removes(pool, attempt);
    }
    assert_holds(pool.launcher(), &[]);
}

/// Returns the first attempt of the first turn of the card numbered `card`.
#[must_use]
pub const fn attempt(card: u128) -> AttemptRef {
    AttemptRef {
        card: CardId::numbered(card),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    }
}

/// Returns the claim of `attempt`, with a token that is that attempt's alone. Its work order is the first sample's, for that attempt, and can be used; and so is what stands beside it as the text that an engine signed, whose signature is written as one and is of no key, since no launcher checks one.
#[must_use]
pub fn claim(attempt: AttemptRef) -> HandedClaim {
    claim_with(attempt, |_| {})
}

/// Returns the claim of `attempt`, as [`claim`] makes it, whose work order is changed by `change`.
///
/// # Panics
///
/// Where `change` leaves an order that is no object, which no claim holds.
#[must_use]
#[expect(
    clippy::panic,
    reason = "a clause asserts for the test that calls it, and its claims are written to read"
)]
pub fn claim_with(attempt: AttemptRef, change: impl FnOnce(&mut Value)) -> HandedClaim {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = attempt;
    let handed = WorkOrder::samples().into_iter().next().and_then(|sample| {
        let mut order = json!(WorkOrder {
            card,
            turn,
            attempt,
            ..sample
        });
        change(&mut order);
        serde_json::from_value(json!({
            "card": card,
            "turn": turn,
            "attempt": attempt,
            "attempt_token": format!("the-token-of-{card}-{}-{}", json!(turn), json!(attempt)),
            "work_order": order,
            "signed_order": {"text": order.to_string(), "key": "k".repeat(43), "signature": "A".repeat(86)},
        }))
        .ok()
    });
    let Some(handed) = handed else {
        panic!("The claim of the card {card} does not read.");
    };
    handed
}

/// Returns card 1's first attempt, and three that each differ from it in one alone of their card, their turn and their number: a launcher that tells attempts apart by less than all three takes one of them for the first.
const fn four_attempts() -> [AttemptRef; 4] {
    let first = attempt(1);
    [
        first,
        attempt(2),
        AttemptRef {
            turn: first.turn.next(),
            ..first
        },
        AttemptRef {
            attempt: first.attempt.next(),
            ..first
        },
    ]
}

/// Asserts that the launcher starts the claim of `attempt`, or leaves it as it is, without a failure.
#[track_caller]
fn assert_starts(pool: &impl PoolUnderTest, attempt: AttemptRef) {
    assert_starts_from(pool, &claim(attempt));
}

/// Asserts that the launcher starts the attempt of `claim`, or leaves it as it is, without a failure.
#[track_caller]
fn assert_starts_from(pool: &impl PoolUnderTest, claim: &HandedClaim) {
    let start = pool.launcher().start(claim);
    assert_eq!(start, Ok(()), "the start of {:?}", claim.attempt_ref());
}

/// Asserts that the launcher removes `attempt` without a failure.
#[track_caller]
fn assert_removes(pool: &impl PoolUnderTest, attempt: AttemptRef) {
    let removal = pool.launcher().remove(attempt);
    assert_eq!(removal, Ok(()), "the removal of {attempt:?}");
}

/// Asserts that something of each of `attempts` runs.
#[track_caller]
fn assert_run(pool: &impl PoolUnderTest, attempts: &[AttemptRef]) {
    for attempt in attempts {
        assert!(pool.runs(*attempt), "{attempt:?} runs");
    }
}

/// Asserts that `launcher` says that its pool holds `attempts`, each once, and no other, in whatever order: the trait promises none.
#[track_caller]
fn assert_holds(launcher: &impl Launcher, attempts: &[AttemptRef]) {
    let mut expected = attempts.to_vec();
    expected.sort_unstable();
    let held = launcher.held().map(|held| {
        let mut held: Vec<_> = held.iter().map(|one| one.attempt).collect();
        held.sort_unstable();
        held
    });
    assert_eq!(held, Ok(expected), "what the pool holds");
}
