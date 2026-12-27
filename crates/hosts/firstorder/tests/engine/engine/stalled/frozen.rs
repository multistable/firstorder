// SPDX-License-Identifier: Apache-2.0
//! The clauses of an engine that freezes between two calls of its stores and wakes: once another engine claimed the lease it keeps nothing more, and within its lease it goes on.
//!
//! A call is here one of the three stores that `stores` wraps, or the one that gives the engine its parts, whatever that one reads and keeps; `stores` says which calls of a beat are none of these.
//!
//! An engine that sleeps with the lease's row in hand holds off every claim, so what another engine does meanwhile is tried after every call after which the sleeper does not hold that row. It holds the row after twelve calls of the beat that moves a card: five as it follows the log, and seven as it advances the card. Two of the twelve are tried, the last before the end of each of the two units, each in a test of its own; the other ten are not. A sleeper may hold the card's row too, so the other engine advances nothing until the sleeper has woken.

use std::time::Duration;

use flow_application::{Failure, hold_lease};
use flow_ports::Failure as Flow;
use pg::Timeouts;

use super::{Both, FINISHED, FOLLOWED, Kept, MOVED, Moving, Part, Stop, UNFOLLOWED};

/// How many claims a test asks for at most while a frozen engine holds the lease's row: each waits for the row as long as the test's lock limit, so that all of them outlast its idle limit three times over.
const CLAIMS: usize = 15;

/// Returns the numbers of the calls of `part` after which an engine that makes the calls of `moving` does not hold the lease's row: a unit takes it at its fence, and holds it until it finishes. A claim takes the row too, within its one call. There is one such call at least: the last of each part keeps a unit.
fn row_free(moving: &Moving, part: Part) -> Vec<usize> {
    let mut held = false;
    let mut free = Vec::new();
    for number in 1..moving.part(part).end {
        let call = moving.name(number);
        held = call == "fence" || (held && call != "finish");
        if !held && moving.part(part).contains(&number) {
            free.push(number);
        }
    }
    assert_eq!(free.last(), Some(&(moving.part(part).end - 1)));
    free
}

/// Checks that a frozen engine keeps nothing of a card's step once another engine has claimed the lease, wherever in `part` of its beat it froze, and that the other goes on from what the first had kept before.
///
/// For each call of the part, but those after which the engine holds the lease's row, an accepted card of its own is made; an engine claims a lease, beats, and freezes once the store has acted in that call; another engine claims the lease 50 s after, and does nothing more; the first wakes, and its beat ends; then the other beats.
async fn check_keeps_nothing(part: Part) {
    let mut both = Both::create().await;
    let moving = both.moving().await;

    for number in row_free(&moving, part) {
        let start = 200 * u32::try_from(number).unwrap();
        let card = both.yes(start).await;

        let claimed = both.hold(start + 60, None);
        let stop = Stop::After(number);
        let other = both.frozen(start + 10, None, stop, claimed).await.unwrap();
        let woken = both.kept(card).await;
        both.works(Some(other.number), &[start + 61]).await;
        let kept = both.kept(card).await;
        both.settled().await;

        let call = moving.name(number);
        assert_eq!(woken, moving.kept_at(number), "call {number}, {call}");
        assert_eq!(
            kept,
            moving.kept_after_the_next(number),
            "call {number}, {call}"
        );
    }
    both.remove().await;
}

/// An engine that froze before its follow was kept, or as it was, follows and moves nothing once another engine has claimed the lease, and the other finishes the card.
///
/// Scenario: for each call that an engine makes of its stores from the claim of its lease until it has kept that it followed an accepted card's two lines, but those after which it holds the lease's row, such a card of its own is made; an engine claims a lease, beats, and freezes once the store has acted in that call; another engine claims the lease 50 s after, and does nothing more; the first wakes, and its beat ends; then the other beats.
///
/// Expected behavior:
/// - once the first engine's beat has ended, only what it had kept before it froze is kept: nothing, or, where the follow was kept, that both lines are followed and the card is due;
/// - after the other's beat, the card moved once, and is due at no time.
#[tokio::test]
async fn an_engine_frozen_in_its_follow_keeps_nothing_once_another_claimed_the_lease() {
    check_keeps_nothing(Part::Follow).await;
}

/// An engine that froze between its follow and its advance moves nothing once another engine has claimed the lease, and the other finishes the card.
///
/// Scenario: for each call that an engine makes of its stores as it reads which cards are due and looks at an accepted card, such a card of its own is made; an engine claims a lease, beats, and freezes once the store has acted in that call; another engine claims the lease 50 s after, and does nothing more; the first wakes, and its beat ends; then the other beats.
///
/// Expected behavior:
/// - once the first engine's beat has ended, only what it had kept before it froze is kept: both lines are followed, the card is due, and it has not moved;
/// - after the other's beat, the card moved once, and is due at no time.
#[tokio::test]
async fn an_engine_frozen_in_its_look_keeps_nothing_once_another_claimed_the_lease() {
    check_keeps_nothing(Part::Look).await;
}

/// An engine that froze as it advanced a card moves nothing once another engine has claimed the lease, though it held the card's lock, and the other finishes the card.
///
/// Scenario: for each call that an engine makes of its stores as it advances an accepted card, but those after which it holds the lease's row, such a card of its own is made; an engine claims a lease, beats, and freezes once the store has acted in that call; another engine claims the lease 50 s after, and does nothing more; the first wakes, and its beat ends; then the other beats.
///
/// Expected behavior:
/// - once the first engine's beat has ended, only what it had kept before it froze is kept: both lines are followed and the card is due, or, where the move was kept, the card moved once;
/// - after the other's beat, the card moved once, and is due at no time.
#[tokio::test]
async fn an_engine_frozen_in_its_advance_keeps_nothing_once_another_claimed_the_lease() {
    check_keeps_nothing(Part::Advance).await;
}

/// Checks that an engine that froze in `part` of its beat and wakes within its lease goes on where it was, and does nothing twice, and that a stand-by which beat while it slept changed nothing.
///
/// For each call of the part, but those after which the engine holds the lease's row, an accepted card of its own is made; an engine that has the lease beats, renews it, and freezes once the store has acted in that call; another engine beats 44 s after the renewal, a second before the lease runs out; the first wakes, and ends its beat.
///
/// The tests' clock is fixed for each unit as its engine is made, so it does not move while the engine sleeps: the units that the engine keeps once awake carry the time of its beat, and not the later one at which it woke. What a clock that moved would change of a due time is not shown here.
async fn check_goes_on(part: Part) {
    let mut both = Both::create().await;
    let moving = both.moving().await;

    for number in row_free(&moving, part) {
        let start = 200 * u32::try_from(number).unwrap();
        let card = both.yes(start).await;
        let mine = both.hold(start + 5, None).await.map(|lease| lease.number);

        let stood_by = async {
            both.works(None, &[start + 54]).await;
            both.kept(card).await
        };
        let stop = Stop::After(number);
        let asleep = both.frozen(start + 10, mine, stop, stood_by).await;
        let kept = both.kept(card).await;
        both.settled().await;

        assert_eq!(asleep, moving.kept_at(number), "call {number}");
        assert_eq!(kept, MOVED, "call {number}");
    }
    both.remove().await;
}

/// An engine that froze by the end of its follow and wakes within its lease goes on, and does nothing twice; a stand-by that beat while it slept changed nothing. The tests' clock does not move while an engine sleeps, as [`check_goes_on`] says.
///
/// Scenario: for each call that an engine makes of its stores from the renewal of its lease until it has kept that it followed an accepted card's two lines, but those after which it holds the lease's row, such a card of its own is made; an engine that has the lease beats, and freezes once the store has acted in that call; another engine beats 44 s after the renewal; the first wakes, and ends its beat.
///
/// Expected behavior:
/// - after the other engine's beat, only what the first had kept before it froze is kept;
/// - once the first engine's beat has ended, the card moved once, its two lines are followed, and it is due at no time, as where no engine slept.
#[tokio::test]
async fn an_engine_that_wakes_in_its_follow_within_its_lease_does_nothing_twice() {
    check_goes_on(Part::Follow).await;
}

/// An engine that froze between its follow and its advance and wakes within its lease goes on, and does nothing twice; a stand-by that beat while it slept changed nothing. The tests' clock does not move while an engine sleeps, as [`check_goes_on`] says.
///
/// Scenario: for each call that an engine makes of its stores as it reads which cards are due and looks at an accepted card, such a card of its own is made; an engine that has the lease beats, and freezes once the store has acted in that call; another engine beats 44 s after the renewal; the first wakes, and ends its beat.
///
/// Expected behavior:
/// - after the other engine's beat, only what the first had kept before it froze is kept;
/// - once the first engine's beat has ended, the card moved once, its two lines are followed, and it is due at no time, as where no engine slept.
#[tokio::test]
async fn an_engine_that_wakes_in_its_look_within_its_lease_does_nothing_twice() {
    check_goes_on(Part::Look).await;
}

/// An engine that froze as it advanced a card and wakes within its lease goes on, and does nothing twice; a stand-by that beat while it slept changed nothing. The tests' clock does not move while an engine sleeps, as [`check_goes_on`] says.
///
/// Scenario: for each call that an engine makes of its stores as it advances an accepted card, but those after which it holds the lease's row, such a card of its own is made; an engine that has the lease beats, and freezes once the store has acted in that call; another engine beats 44 s after the renewal; the first wakes, and ends its beat.
///
/// Expected behavior:
/// - after the other engine's beat, only what the first had kept before it froze is kept;
/// - once the first engine's beat has ended, the card moved once, its two lines are followed, and it is due at no time, as where no engine slept.
#[tokio::test]
async fn an_engine_that_wakes_in_its_advance_within_its_lease_does_nothing_twice() {
    check_goes_on(Part::Advance).await;
}

/// Checks that an engine frozen at `stop`, with the lease's row in hand, holds off every claim until the database ends its idle session, that a claim then succeeds, and that what the engine finishes late is not kept: `kept` is what the database keeps while it sleeps, and still once its beat has ended.
///
/// On a database that lets a unit wait 200 ms for a lock and sit idle for 1 s, an accepted card is made; an engine claims a lease at 10 s, beats, and freezes at `stop`; another engine asks for the lease at 60 s, long after the first's ran out, again and again, each claim waiting for the row in the database, until one is given it; the first engine wakes, and its beat ends; then the other beats twice.
async fn check_holds_off(stop: Stop, kept: &Kept) {
    let mut both = Both::create_with(Timeouts {
        lock: Duration::from_millis(200),
        idle: Duration::from_secs(1),
    })
    .await;
    let card = both.yes(5).await;

    let claimed = async {
        let cell = both.cell(60);
        let first = hold_lease(&cell, None).await;
        let mut last = first.clone();
        for _ in 1..CLAIMS {
            if last != Err(Failure::Flow(Flow::Busy)) {
                break;
            }
            last = hold_lease(&cell, None).await;
        }
        (first, last, both.kept(card).await)
    };
    let (first, last, asleep) = both.frozen(10, None, stop, claimed).await;
    let woken = both.kept(card).await;
    let other = last.unwrap().unwrap().number;
    both.works(Some(other), &[61, 62]).await;
    let after = both.kept(card).await;
    both.remove().await;

    assert_eq!(first, Err(Failure::Flow(Flow::Busy)));
    assert_eq!(asleep, *kept);
    assert_eq!(woken, *kept);
    assert_eq!(after, FINISHED);
}

/// An engine frozen before it keeps its follow, with the lease's row in hand, holds off a claim until its session ends; the claim then succeeds, and the follow that the engine finishes late is not kept.
///
/// Scenario: a card is created at 5 s and accepted; an engine claims a lease at 10 s, follows the card's lines, and freezes before it keeps that unit; another engine asks for the lease at 60 s, long after the first's ran out, and again until it is given it, once the database has ended the first engine's idle session; the first engine wakes and finishes its unit; then the other beats twice.
///
/// Expected behavior:
/// - the other's first claim fails as busy, and a later one is given the lease;
/// - what is kept is the same before the first engine woke and after: neither line followed, and the card not due;
/// - after the other's beats, the card moved once, every line is followed, and the card is due at no time.
#[tokio::test]
async fn an_engine_frozen_in_its_follow_with_the_leases_row_in_hand_holds_off_a_claim_until_its_session_ends()
 {
    check_holds_off(Stop::Before(&["mark_due", "finish"]), &UNFOLLOWED).await;
}

/// An engine frozen before it keeps a card's move, with the lease's row in hand, holds off a claim until its session ends; the claim then succeeds, and the move that the engine finishes late is not kept.
///
/// Scenario: a card is created at 5 s and accepted; an engine claims a lease at 10 s, follows the card's lines, moves the card, and freezes before it keeps that unit; another engine asks for the lease at 60 s, long after the first's ran out, and again until it is given it, once the database has ended the first engine's idle session; the first engine wakes and finishes its unit; then the other beats twice.
///
/// Expected behavior:
/// - the other's first claim fails as busy, and a later one is given the lease;
/// - what is kept is the same before the first engine woke and after: the lines followed and the card due, with no move;
/// - after the other's beats, the card moved once, every line is followed, and the card is due at no time.
#[tokio::test]
async fn an_engine_frozen_in_its_advance_with_the_leases_row_in_hand_holds_off_a_claim_until_its_session_ends()
 {
    check_holds_off(Stop::Before(&["keep_due", "finish"]), &FOLLOWED).await;
}
