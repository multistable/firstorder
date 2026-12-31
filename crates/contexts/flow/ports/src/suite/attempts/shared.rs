// SPDX-License-Identifier: Apache-2.0
//! The clauses of the turn hosts' side: an attempt that a unit shares is read as the engine and its pool left it; units that share one wait for a change of it alone; each organisation's are its own; and a call out of the unit's order is misused.

use flow_domain::{Attempt, LeaseNumber};
use wire::Time;
use wire::access::OrganisationId;
use wire::flow::{AttemptRef, WorkOrder};

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, card, case, engine, offer, order, organisation, ready, sure, turn,
};
use crate::{Attempts, Failure, NOT_THE_ATTEMPTS_ORGANISATIONS, Pools, Store, TurnHosts};

/// What a unit that shares an attempt reads of it: where it is, and since when it is stopped.
pub(super) type Read = Option<(Attempt, Option<Time>)>;

/// Returns what a unit of the organisation `id` that shares `attempt` reads of it, as a turn host's request does; the unit writes nothing, and ends here.
pub(super) async fn read<S: Stores>(stores: &S, id: &OrganisationId, attempt: AttemptRef) -> Read {
    let unit = stores.begin_for_a_host(id).await;
    let shared = stores.hosts_of(id).share_attempt(unit, attempt).await;
    let (unit, kept) = sure(shared, "share_attempt");
    stores.finish(unit).await;
    kept.map(|kept| {
        assert_eq!(kept.attempt, attempt);
        (kept.is, kept.stopped)
    })
}

/// Stops `attempt` of the organisation `id` at `since`, in a unit of the engine's of that time.
pub(super) async fn stop<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    number: LeaseNumber,
    attempt: AttemptRef,
    since: Time,
) {
    let unit = ready(stores, id, since, number, attempt.card).await;
    let attempts = stores.attempts_of(id);
    let stopped = attempts.keep_stopped(unit, attempt.card, attempt.turn, since);
    stores.finish(sure(stopped.await, "keep_stopped")).await;
}

/// Offers `order`'s attempt in the organisation `id` at 1 s, and has it claimed.
pub(in crate::suite) async fn handed_out<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    number: LeaseNumber,
    order: &WorkOrder,
) {
    assert!(offer(stores, id, number, at(1, 0), order).await);
    stores.take_attempt(id, order.card, order.turn).await;
}

/// An attempt that a unit shares is read as it stands, by its number: offered, claimed, leaving since its claim lapsed, and leaving since a stop, which says since when; and an attempt that is gone, or whose turn has another now, reads as none.
///
/// Scenario: the attempt 1 of the card 1's turn 1 is offered at 1 s, claimed, lapsed at 2 s, stopped at 3 s and removed as gone at 4 s, and the attempt 2 is offered in its place. The attempt 1 is shared, in a unit of its own, before the first of these and after each. Once it is claimed, its attempt 2 is shared too, and one of the turn 2, neither of which is there.
///
/// Expected behavior:
/// - the attempt 1 reads as none, then as offered, claimed, leaving with no stop, leaving since 3 s, and none again, before and after the attempt 2 is there;
/// - each that is not there reads as none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_attempt_that_a_unit_shares_is_read_as_it_stands<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    let [first, second] = [1, 2].map(|n| order(ORGANISATION, 1, 1, n));
    let elsewhere = order(ORGANISATION, 1, 2, 1).attempt_ref();
    let own = first.attempt_ref();
    let attempts = stores.attempts();

    let mut met = vec![read(stores, &ours, own).await];
    assert!(offer(stores, &ours, number, at(1, 0), &first).await);
    met.push(read(stores, &ours, own).await);
    stores.take_attempt(&ours, card(1), turn(1)).await;
    met.push(read(stores, &ours, own).await);
    let others = [second.attempt_ref(), elsewhere];
    let mut beside = Vec::new();
    for other in others {
        beside.push(read(stores, &ours, other).await);
    }
    let unit = ready(stores, &ours, at(2, 0), number, card(1)).await;
    let lapsed = attempts.keep_lapsed(unit, card(1), turn(1), at(2, 0)).await;
    stores.finish(sure(lapsed, "keep_lapsed")).await;
    met.push(read(stores, &ours, own).await);
    stop(stores, &ours, number, own, at(3, 0)).await;
    met.push(read(stores, &ours, own).await);
    let unit = ready(stores, &ours, at(4, 0), number, card(1)).await;
    let gone = attempts.remove_gone(unit, own).await;
    stores.finish(sure(gone, "remove_gone")).await;
    met.push(read(stores, &ours, own).await);
    assert!(offer(stores, &ours, number, at(5, 0), &second).await);
    met.push(read(stores, &ours, own).await);

    assert_eq!(
        met,
        [
            None,
            Some((Attempt::Offered, None)),
            Some((Attempt::Claimed, None)),
            Some((Attempt::Leaving, None)),
            Some((Attempt::Leaving, Some(at(3, 0)))),
            None,
            None,
        ]
    );
    assert_eq!(beside, [None, None]);
}

/// Units that share one attempt wait for no other that shares it, and for one that changes it: a unit that shares an attempt which the engine is stopping waits for it, and then reads the stop; and one that stops an attempt waits for a unit that shares it.
///
/// Scenario: the attempt 1 of the card 1's turn 1 is claimed. Two units share it at once, and the first is let go. The engine's unit is then asked to lock the card's attempts, and once it waits, the second is let go; it stops the attempt at 3 s, and before it is kept, a third unit is asked to share the attempt; once it waits, the engine's is kept.
///
/// Expected behavior:
/// - both of the first two read the attempt as claimed, while the other is open;
/// - the engine's waits for the second alone, which the store's tests see;
/// - the third waits for the engine's, and reads the attempt as leaving, stopped since 3 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn units_that_share_an_attempt_wait_for_a_change_of_it_alone<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    let first = order(ORGANISATION, 1, 1, 1);
    let attempt = first.attempt_ref();
    handed_out(stores, &ours, number, &first).await;
    let (attempts, hosts) = (stores.attempts(), stores.hosts_of(&ours));

    let mut units = Vec::new();
    for _ in 0..2 {
        let unit = stores.begin_for_a_host(&ours).await;
        let shared = hosts.share_attempt(unit, attempt).await;
        let (unit, kept) = sure(shared, "share_attempt");
        units.push((unit, kept.map(|kept| kept.is)));
    }
    let at_once: Vec<_> = units.iter().map(|(_, is)| *is).collect();
    let holding = units.pop().map(|(unit, _)| unit);
    for (unit, _) in units {
        stores.finish(unit).await;
    }
    let holding = sure(holding.ok_or("none"), "a unit that shares the attempt");
    let unit = stores.begin(at(3, 0)).await;
    let (locked, ()) = stores
        .both(attempts.lock_attempts(unit, card(1)), async {
            stores.waiting().await;
            stores.finish(holding).await;
        })
        .await;
    let (unit, _) = sure(locked, "lock_attempts");
    let unit = sure(stores.store().fence(unit, number).await, "fence");
    let stopping = attempts
        .keep_stopped(unit, card(1), turn(1), at(3, 0))
        .await;
    let stopping = sure(stopping, "keep_stopped");
    let (after, ()) = stores
        .both(read(stores, &ours, attempt), async {
            stores.waiting().await;
            stores.finish(stopping).await;
        })
        .await;

    assert_eq!(at_once, [Some(Attempt::Claimed); 2]);
    assert_eq!(after, Some((Attempt::Leaving, Some(at(3, 0)))));
}

/// One card's id and one turn's number name an attempt in each of two organisations, and a unit that shares the one reads nothing of the other; and a unit that is not bound to the store's organisation is misused by each call, by the attempts' side's one sentence for it.
///
/// Scenario: `acme` and `beta` each claim the attempt 1 of their card 1's turn 1, and `acme`'s is stopped at 2 s; `beta` alone claims that of the turn 2. Each attempt of the turn 1 is shared in its own organisation, and `beta`'s of the turn 2 in `acme`; and so is an attempt by `acme`'s store in a unit of `beta`, and in a unit bound to none.
///
/// Expected behavior:
/// - `acme`'s reads as leaving, and `beta`'s as claimed; and `acme` has none of the turn 2;
/// - each of the last two is `Misused` of [`NOT_THE_ATTEMPTS_ORGANISATIONS`], the whole failure compared.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_shares_an_attempt_of_its_own_organisation_alone<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let number = engine(stores, at(0, 0)).await;
    let [ours, theirs] = [ORGANISATION, OTHER].map(|id| order(id, 1, 1, 1));
    handed_out(stores, &acme, number, &ours).await;
    handed_out(stores, &beta, number, &theirs).await;
    let second = order(OTHER, 1, 2, 1);
    handed_out(stores, &beta, number, &second).await;
    let attempt = ours.attempt_ref();
    stop(stores, &acme, number, attempt, at(2, 0)).await;

    let met = [
        read(stores, &acme, attempt).await,
        read(stores, &beta, attempt).await,
        read(stores, &acme, second.attempt_ref()).await,
    ];
    let hosts = stores.hosts_of(&acme);
    let mut refused = Vec::new();
    for unit in [stores.begin_for_a_host(&beta).await, stores.unbound().await] {
        refused.push(hosts.share_attempt(unit, attempt).await.err());
    }

    assert_eq!(
        met,
        [
            Some((Attempt::Leaving, Some(at(2, 0)))),
            Some((Attempt::Claimed, None)),
            None,
        ]
    );
    let misused = Some(Failure::Misused(NOT_THE_ATTEMPTS_ORGANISATIONS));
    assert_eq!(refused, vec![misused; 2]);
}

/// The share of an attempt out of the unit's order is `Misused`, and the order that the port states is not.
///
/// Scenario: the attempts of the card 1's turns 1 and 2 are claimed. Fresh units each make one call out of order: that of the turn 1 shared after that of the turn 2, and after the organisation's row. Last, one unit shares that of the turn 1, twice, then that of the turn 2, and shares the organisation's row.
///
/// Expected behavior:
/// - each call but the last unit's is `Misused`;
/// - each call of the last unit is done.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_call_of_the_turn_hosts_out_of_order_is_misused<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    let [first, second] = [1, 2].map(|n| order(ORGANISATION, 1, n, 1));
    for order in [&first, &second] {
        handed_out(stores, &ours, number, order).await;
    }
    let [first, second] = [first, second].map(|order| order.attempt_ref());
    let hosts = stores.hosts_of(&ours);

    let unit = stores.begin_for_a_host(&ours).await;
    let (unit, _) = sure(hosts.share_attempt(unit, second).await, "share_attempt");
    let after_another = hosts.share_attempt(unit, first).await.err();
    let unit = stores.begin_for_a_host(&ours).await;
    let shared = stores.pools_of(&ours).share_organisation(unit).await;
    let (unit, _) = sure(shared, "share_organisation");
    let after_the_row = hosts.share_attempt(unit, first).await.err();

    let mut unit = stores.begin_for_a_host(&ours).await;
    for attempt in [first, first, second] {
        let shared = hosts.share_attempt(unit, attempt).await;
        unit = sure(shared, "share_attempt").0;
    }
    let shared = stores.pools_of(&ours).share_organisation(unit).await;
    stores.finish(sure(shared, "share_organisation").0).await;

    let met = [after_another, after_the_row];
    let cases: Vec<_> = met.iter().map(|met| case(met.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 2], "{met:?}");
}
