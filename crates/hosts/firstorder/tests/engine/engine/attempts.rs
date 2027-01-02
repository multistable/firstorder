// SPDX-License-Identifier: Apache-2.0
//! The use cases of a turn's attempt: one offered, and one stopped, each in a unit of the board's store that the test begins, fences and finishes, as the engine does with its own.

use std::sync::Mutex;

use flow_application::{Attempt, Attempts, KeptAttempt, LeaseNumber, OfferTo, Store as _};
use flow_domain::Queued;
use flow_infrastructure::PostgresAttempts;
use flow_ports::{Failure, KeptOffer};
use wire::Time;
use wire::board::{CardId, Priority, Seq};
use wire::flow::{AttemptRef, SignedOrder, TurnNumber, WorkOrder};

use super::{Both, at, card, offered, order, stopped};

/// The unit that the board's store and the attempts' share.
type Unit = <PostgresAttempts as Attempts>::Unit;

/// The store of the attempts that passes every call to the real one, and notes the time that each `keep_offer` is given.
struct Noted {
    /// The real store.
    real: PostgresAttempts,
    /// The times given, in the order of the calls.
    times: Mutex<Vec<Time>>,
}

impl Attempts for Noted {
    type Unit = Unit;

    async fn lock_attempts(
        &self,
        unit: Unit,
        card: CardId,
    ) -> Result<(Unit, Vec<KeptAttempt>), Failure> {
        self.real.lock_attempts(unit, card).await
    }

    async fn offer_to(&self, unit: Unit) -> Result<(Unit, OfferTo), Failure> {
        self.real.offer_to(unit).await
    }

    async fn pause_line(&self, unit: Unit) -> Result<(Unit, Option<Seq>), Failure> {
        self.real.pause_line(unit).await
    }

    async fn keep_offer(
        &self,
        unit: Unit,
        order: &WorkOrder,
        at: Time,
        queued: Queued,
    ) -> Result<Option<Unit>, Failure> {
        self.times.lock().unwrap().push(at);
        self.real.keep_offer(unit, order, at, queued).await
    }

    async fn keep_priority(
        &self,
        unit: Unit,
        attempt: AttemptRef,
        priority: Priority,
    ) -> Result<Unit, Failure> {
        self.real.keep_priority(unit, attempt, priority).await
    }

    async fn offer_of(
        &self,
        unit: Unit,
        card: CardId,
    ) -> Result<(Unit, Option<KeptOffer>), Failure> {
        self.real.offer_of(unit, card).await
    }

    async fn unsigned(&self, unit: Unit) -> Result<(Unit, Vec<CardId>), Failure> {
        self.real.unsigned(unit).await
    }

    async fn keep_signature(
        &self,
        unit: Unit,
        attempt: AttemptRef,
        signed: &SignedOrder,
    ) -> Result<Unit, Failure> {
        self.real.keep_signature(unit, attempt, signed).await
    }

    async fn remove_offer(
        &self,
        unit: Unit,
        card: CardId,
        turn: TurnNumber,
    ) -> Result<Unit, Failure> {
        self.real.remove_offer(unit, card, turn).await
    }

    async fn remove_gone(&self, unit: Unit, attempt: AttemptRef) -> Result<Unit, Failure> {
        self.real.remove_gone(unit, attempt).await
    }

    async fn keep_stopped(
        &self,
        unit: Unit,
        card: CardId,
        turn: TurnNumber,
        since: Time,
    ) -> Result<Unit, Failure> {
        self.real.keep_stopped(unit, card, turn, since).await
    }

    async fn keep_lapsed(
        &self,
        unit: Unit,
        card: CardId,
        turn: TurnNumber,
        since: Time,
    ) -> Result<Unit, Failure> {
        self.real.keep_lapsed(unit, card, turn, since).await
    }
}

/// Begins a unit at `seconds`, as the engine begins one that writes an attempt of the card 1: it locks the card, then its attempts, which it returns, and is fenced for `lease`.
async fn ready(both: &Both, seconds: u32, lease: LeaseNumber) -> (Unit, Vec<KeptAttempt>) {
    let unit = both.locked(seconds, &[card(1)]).await;
    let (unit, kept) = both.attempts().lock_attempts(unit, card(1)).await.unwrap();
    (both.flow().fence(unit, lease).await.unwrap(), kept)
}

/// Stops the one attempt of the card 1, as [`stopped`] does, and returns since when it is leaving, or none where it was withdrawn (of an offer), with the card's attempts after it.
async fn left(
    both: &Both,
    seconds: u32,
    lease: LeaseNumber,
) -> (Option<Time>, Vec<(Attempt, Option<Time>)>) {
    let since = stopped(both, seconds, lease, 1).await;
    let (_, after) = ready(both, seconds, lease).await;
    let after = after.iter().map(|kept| (kept.is, kept.stopped));
    (since, after.collect())
}

/// An attempt is offered at its unit's own time, and the next of its turn only once the one before no longer stands.
///
/// Scenario: a lease is claimed. The attempt 1 of the card 1's first turn is offered in a unit at 2 s, by a store that notes the time that it is given, and the attempt 2 in one at 3 s; a unit at 4 s stops the attempt 1; and the attempt 2 is offered in one at 5 s.
///
/// Expected behavior:
/// - the attempt 1 is offered, the attempt 2 is answered that one stands, and is offered once the first is withdrawn (of an offer);
/// - the store is given 2 s, 3 s and 5 s;
/// - the card has the attempt 2 alone at the end, offered.
#[tokio::test]
async fn an_attempt_is_offered_at_its_units_time_once_the_one_before_is_there_no_more() {
    let both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let noted = Noted {
        real: both.attempts(),
        times: Mutex::default(),
    };
    let first = order(&both, 1, 1);
    let next = order(&both, 1, 2);

    let mut answered = vec![offered(&both, &noted, 2, lease, &first).await];
    answered.push(offered(&both, &noted, 3, lease, &next).await);
    let (since, after) = left(&both, 4, lease).await;
    answered.push(offered(&both, &noted, 5, lease, &next).await);
    let (_, kept) = ready(&both, 6, lease).await;
    both.remove().await;

    assert_eq!(answered, [true, false, true]);
    assert_eq!((since, after), (None, vec![]));
    assert_eq!(noted.times.into_inner().unwrap(), [at(2), at(3), at(5)]);
    let stands: Vec<_> = kept
        .iter()
        .map(|kept| (kept.attempt.attempt, kept.is))
        .collect();
    assert_eq!(stands, [(next.attempt, Attempt::Offered)]);
}

/// A stop asks a claimed attempt to go, whether or not its claim lapsed before, since the time of the first stop's unit, and leaves it standing; a later stop changes nothing.
///
/// Scenario: a lease is claimed, and the attempt 1 of the card 1's first turn is offered at 2 s. A pool claims it, by hand, and units at 4 s and at 5 s each stop it. It is then deleted by hand, and the same is done again of an attempt whose claim lapsed, by hand too, before the stops.
///
/// Expected behavior:
/// - each stop answers that the attempt is leaving since 4 s;
/// - after each, it stands, leaving, stopped since 4 s.
#[tokio::test]
async fn a_stop_asks_a_claimed_attempt_to_go_since_the_first_stops_time() {
    let both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let first = order(&both, 1, 1);
    let mut answered = Vec::new();
    for lapsed in [None, Some("UPDATE attempts SET lapsed_at = offered_at")] {
        assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
        both.claimed_by_hand().await;
        if let Some(lapsed) = lapsed {
            both.empty.kept(lapsed).await.unwrap();
        }

        answered.push(left(&both, 4, lease).await);
        answered.push(left(&both, 5, lease).await);
        both.empty.kept("DELETE FROM attempts").await.unwrap();
    }
    both.remove().await;

    let since = Some(at(4));
    let leaving = (since, vec![(Attempt::Leaving, since)]);
    assert_eq!(answered, vec![leaving; 4]);
}
