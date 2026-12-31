// SPDX-License-Identifier: Apache-2.0
//! The clauses of an engine that freezes between two calls of its stores and wakes: once another engine claimed the lease it keeps nothing more, within its lease it goes on, and it takes up no effect (an act owed outside) that another took up meanwhile.
//!
//! A call is here one of the three stores that `stores` wraps, or the one that gives the engine its parts, whatever that one reads and keeps; `stores` says which calls of a beat are none of these.
//!
//! An engine that sleeps with the lease's row in hand holds off every claim, so what another engine does meanwhile is tried after every call after which the sleeper does not hold that row. It holds the row after twelve calls of the beat that moves a card: five as it follows the log, and seven as it advances the card. Two of the twelve are tried, the last before the end of each of the two units, each in a test of its own; the other ten are not. A sleeper may hold the card's row too, so the other engine advances nothing until the sleeper has woken.

use std::time::Duration;

use flow_application::{Engine as _, Failure, InOrganisation as _, KeptEffect, hold_lease};
use flow_ports::Failure as Flow;
use landing_application::testing::found;
use pg::Timeouts;
use wire::landing::PullState;

use super::super::at;
use super::super::effects::{again, scripted};
use super::{Both, FINISHED, FOLLOWED, Kept, MOVED, Moving, Part, Stall, Stop, UNFOLLOWED};

/// Ends the session that sits idle in a transaction with a lock on the lease's row, and waits until it is gone, and its locks with it: a frozen engine's. The session of a claim that was refused is none of these: its transaction failed, which the server tells apart from one that is idle. The role that runs it is the one that the engines' stores run as, which may end its own sessions. The minute that it waits is far more than the runner gives a test, so that no test meets its end.
const END_THE_SLEEPERS_SESSION: &str = "SELECT pg_terminate_backend(session.pid, 60000)
    FROM pg_stat_activity AS session JOIN pg_locks AS held ON held.pid = session.pid
    WHERE session.datname = current_database() AND session.state = 'idle in transaction'
        AND held.relation = 'fleet'::regclass AND held.mode = 'RowShareLock'";

/// Returns the numbers of the calls of `part` after which an engine that makes the calls of `moving` does not hold the lease's row: a unit takes it at its fence, and holds it until it finishes. A claim takes the row too, within its one call. There is one such call at least: at the last of each part, no unit is open.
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

/// An engine that froze before the end of its look for what no engine signed, or at it, follows and moves nothing once another engine has claimed the lease, and the other finishes the card.
///
/// Scenario: for each call that an engine makes of its stores from the claim of its lease until it has looked in the organisation, an accepted card of its own is made; an engine claims a lease, beats, and freezes once the store has acted in that call; another engine claims the lease 50 s after, and does nothing more; the first wakes, and its beat ends; then the other beats.
///
/// Expected behavior:
/// - once the first engine's beat has ended, nothing of it is kept: neither line is followed, and the card is not due;
/// - after the other's beat, the card moved once, and is due at no time.
#[tokio::test]
async fn an_engine_frozen_in_its_look_keeps_nothing_once_another_claimed_the_lease() {
    check_keeps_nothing(Part::Look).await;
}

/// An engine that froze before its follow was kept, or as it was, follows and moves nothing once another engine has claimed the lease, and the other finishes the card.
///
/// Scenario: for each call that an engine makes of its stores after its look until it has kept that it followed an accepted card's two lines, but those after which it holds the lease's row, such a card of its own is made; an engine claims a lease, beats, and freezes once the store has acted in that call; another engine claims the lease 50 s after, and does nothing more; the first wakes, and its beat ends; then the other beats.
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
/// Scenario: for each call that an engine makes of its stores as it reads which cards are due and the policy in force, an accepted card of its own is made; an engine claims a lease, beats, and freezes once the store has acted in that call; another engine claims the lease 50 s after, and does nothing more; the first wakes, and its beat ends; then the other beats.
///
/// Expected behavior:
/// - once the first engine's beat has ended, only what it had kept before it froze is kept: both lines are followed, the card is due, and it has not moved;
/// - after the other's beat, the card moved once, and is due at no time.
#[tokio::test]
async fn an_engine_frozen_before_its_advance_keeps_nothing_once_another_claimed_the_lease() {
    check_keeps_nothing(Part::Due).await;
}

/// An engine that froze as it advanced a card, or after it, moves nothing once another engine has claimed the lease, though it held the card's lock, and the other finishes the card.
///
/// Scenario: for each call that an engine makes of its stores as it advances an accepted card, and then reads which effects are due, but those after which it holds the lease's row, such a card of its own is made; an engine claims a lease, beats, and freezes once the store has acted in that call; another engine claims the lease 50 s after, and does nothing more; the first wakes, and its beat ends; then the other beats.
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

/// An engine that froze by the end of its look for what no engine signed and wakes within its lease goes on, and does nothing twice; a stand-by that beat while it slept changed nothing. The tests' clock does not move while an engine sleeps, as [`check_goes_on`] says.
///
/// Scenario: for each call that an engine makes of its stores from the renewal of its lease until it has looked in the organisation, an accepted card of its own is made; an engine that has the lease beats, and freezes once the store has acted in that call; another engine beats 44 s after the renewal; the first wakes, and ends its beat.
///
/// Expected behavior:
/// - after the other engine's beat, nothing of the first's is kept;
/// - once the first engine's beat has ended, the card moved once, its two lines are followed, and it is due at no time, as where no engine slept.
#[tokio::test]
async fn an_engine_that_wakes_in_its_look_within_its_lease_does_nothing_twice() {
    check_goes_on(Part::Look).await;
}

/// An engine that froze in its follow and wakes within its lease goes on, and does nothing twice; a stand-by that beat while it slept changed nothing. The tests' clock does not move while an engine sleeps, as [`check_goes_on`] says.
///
/// Scenario: for each call that an engine makes of its stores after its look until it has kept that it followed an accepted card's two lines, but those after which it holds the lease's row, such a card of its own is made; an engine that has the lease beats, and freezes once the store has acted in that call; another engine beats 44 s after the renewal; the first wakes, and ends its beat.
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
/// Scenario: for each call that an engine makes of its stores as it reads which cards are due and the policy in force, an accepted card of its own is made; an engine that has the lease beats, and freezes once the store has acted in that call; another engine beats 44 s after the renewal; the first wakes, and ends its beat.
///
/// Expected behavior:
/// - after the other engine's beat, only what the first had kept before it froze is kept;
/// - once the first engine's beat has ended, the card moved once, its two lines are followed, and it is due at no time, as where no engine slept.
#[tokio::test]
async fn an_engine_that_wakes_before_its_advance_within_its_lease_does_nothing_twice() {
    check_goes_on(Part::Due).await;
}

/// An engine that froze as it advanced a card, or after it, and wakes within its lease goes on, and does nothing twice; a stand-by that beat while it slept changed nothing. The tests' clock does not move while an engine sleeps, as [`check_goes_on`] says.
///
/// Scenario: for each call that an engine makes of its stores as it advances an accepted card, and then reads which effects are due, but those after which it holds the lease's row, such a card of its own is made; an engine that has the lease beats, and freezes once the store has acted in that call; another engine beats 44 s after the renewal; the first wakes, and ends its beat.
///
/// Expected behavior:
/// - after the other engine's beat, only what the first had kept before it froze is kept;
/// - once the first engine's beat has ended, the card moved once, its two lines are followed, and it is due at no time, as where no engine slept.
#[tokio::test]
async fn an_engine_that_wakes_in_its_advance_within_its_lease_does_nothing_twice() {
    check_goes_on(Part::Advance).await;
}

/// Checks that an engine frozen at `stop`, with the lease's row in hand, holds off a claim until its session ends, that a claim then succeeds, and that what the engine finishes late is not kept: `kept` is what the database keeps while it sleeps, and still once its beat has ended.
///
/// An accepted card is made; an engine claims a lease at 10 s, beats, and freezes at `stop`; another engine asks for the lease at 60 s, long after the first's ran out, and is refused; the test ends the first's session, and the other asks again; the first engine wakes, and its beat ends; then the other beats twice.
///
/// In a deployment it is the database that ends such a session, once it has sat idle in its transaction for as long as its connection's setting allows; `a_transaction_idle_for_too_long_is_lost_at_its_next_use`, of `firstorder-pg`'s own tests, holds that it does. Here a transaction may sit idle for ever, and the test ends the session, once it has seen the claim refused. So nothing races a clock: however late the first claim comes, the row is held, and its wait of 200 ms ends in the refusal; and the second comes once the session is gone, and finds the row free.
async fn check_holds_off(stop: Stop, kept: &Kept) {
    let mut both = Both::create_with(Timeouts {
        lock: Duration::from_millis(200),
        idle: Duration::ZERO,
    })
    .await;
    let card = both.yes(5).await;

    let claimed = async {
        let refused = hold_lease(&both.cell(60), None).await;
        assert_eq!(refused, Err(Failure::Flow(Flow::Busy)));
        both.empty.kept(END_THE_SLEEPERS_SESSION).await.unwrap();
        let given = hold_lease(&both.cell(60), None).await;
        (given, both.kept(card).await)
    };
    let (given, asleep) = both.frozen(10, None, stop, claimed).await;
    let woken = both.kept(card).await;
    let other = given.unwrap().unwrap().number;
    both.works(Some(other), &[61, 62]).await;
    let after = both.kept(card).await;
    both.remove().await;

    assert_eq!(asleep, *kept);
    assert_eq!(woken, *kept);
    assert_eq!(after, FINISHED);
}

/// An engine frozen before it keeps its follow, with the lease's row in hand, holds off a claim until its session ends; the claim then succeeds, and the follow that the engine finishes late is not kept.
///
/// Scenario: a card is created at 5 s and accepted; an engine claims a lease at 10 s, follows the card's lines, and freezes before it keeps that unit; another engine asks for the lease at 60 s, long after the first's ran out, and again once the first engine's session was ended; the first engine wakes and finishes its unit; then the other beats twice.
///
/// Expected behavior:
/// - the other's first claim fails as busy, and its second is given the lease;
/// - what is kept is the same before the first engine woke and after: neither line followed, and the card not due;
/// - after the other's beats, the card moved once, every line is followed, and the card is due at no time.
#[tokio::test]
async fn an_engine_frozen_in_its_follow_with_the_leases_row_in_hand_holds_off_a_claim_until_its_session_ends()
 {
    check_holds_off(Stop::Before(&["mark_due", "finish"]), &UNFOLLOWED).await;
}

/// An engine frozen before it keeps a card's move, with the lease's row in hand, holds off a claim until its session ends; the claim then succeeds, and the move that the engine finishes late is not kept.
///
/// Scenario: a card is created at 5 s and accepted; an engine claims a lease at 10 s, follows the card's lines, moves the card, and freezes before it keeps that unit; another engine asks for the lease at 60 s, long after the first's ran out, and again once the first engine's session was ended; the first engine wakes and finishes its unit; then the other beats twice.
///
/// Expected behavior:
/// - the other's first claim fails as busy, and its second is given the lease;
/// - what is kept is the same before the first engine woke and after: the lines followed and the card due, with no move;
/// - after the other's beats, the card moved once, every line is followed, and the card is due at no time.
#[tokio::test]
async fn an_engine_frozen_in_its_advance_with_the_leases_row_in_hand_holds_off_a_claim_until_its_session_ends()
 {
    check_holds_off(Stop::Before(&["keep_due", "finish"]), &FOLLOWED).await;
}

/// An engine that froze as it took up an effect (an act owed outside), once it had read the effect's row and before it locked its card, begins no try of it where another engine made one meanwhile: it goes by the row as the card's lock gives it, and not as it read it first, so that no two engines take up one effect that is due once.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. An engine whose units are at 12 s performs the effect, and freezes once it has read the row, before it locks the card; another performs the effect at 10 s, over a forge that answers that the pull is open; then the first wakes.
///
/// Expected behavior:
/// - the other's try is settled, and the effect is due again at the floor, 900 s after it;
/// - the first answers that the next try may begin then;
/// - the row is as the other left it, with one try, due then.
#[tokio::test]
async fn an_engine_frozen_as_it_takes_up_an_effect_begins_no_try_once_another_made_one() {
    let mut both = Both::create().await;
    let (_, _, effect) = both.owing_a_reading(&[1]).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);
    let stall = Stall::at(Stop::Before(&["effect", "lock_if_free"]));
    let engine = both.stalled(12, &stall);
    let within = engine.in_organisation(&both.organisation).await.unwrap();

    let mut rest = None;
    let mut performing = Box::pin(within.perform(effect.id, &mut rest));
    tokio::select! {
        biased;
        () = stall.reached() => {}
        performed = &mut performing => panic!("it was performed before the stop: {performed:?}"),
    }
    let other = both.performs(10, effect, &forge).await;
    stall.let_go();
    let woken = performing.await;
    let kept = both.owing().await;
    both.remove().await;

    assert_eq!(other, Ok(again(910)));
    assert_eq!(woken, Ok(again(910)));
    let settled = KeptEffect {
        tries: 1,
        due: at(910),
        ..effect
    };
    assert_eq!(kept, settled);
}
