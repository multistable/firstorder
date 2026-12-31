// SPDX-License-Identifier: Apache-2.0
//! The clauses of the mark that a report answered to stop leaves on its attempt: it is kept once, whether a report or the engine leaves it, and is read by the engine too; and it is kept in its own organisation, in the unit's order alone.

use flow_domain::Attempt;
use wire::Time;
use wire::access::OrganisationId;
use wire::flow::AttemptRef;

use super::shared::{handed_out, read, stop};
use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, attempts_in, card, case, engine, offer, order, organisation, sure,
};
use crate::{Failure, NOT_THE_ATTEMPTS_ORGANISATIONS, TurnHosts};

/// Marks `attempt` of the organisation `id` as stopped since `since`, in a unit that locks it alone, as a turn host's report does.
async fn mark<S: Stores>(stores: &S, id: &OrganisationId, attempt: AttemptRef, since: Time) {
    let hosts = stores.hosts_of(id);
    let unit = stores.begin_for_a_host(id).await;
    let (unit, _) = sure(hosts.lock_attempt(unit, attempt).await, "lock_attempt");
    let marked = hosts.mark_stopped(unit, attempt, since).await;
    stores.finish(sure(marked, "mark_stopped")).await;
}

/// An attempt that a report marks as stopped is leaving since then, for its turn host and for the engine, and stays stopped since the first mark, whether that is a report's or the engine's; no other attempt of its card is marked with it.
///
/// Scenario: the attempts of the card 1's turns 1, 2 and 3 are claimed. That of the turn 1 is marked at 2 s and 7 µs, and again at 3 s. The engine stops that of the turn 2 at 4 s, and it is marked at 5 s. Each is read as its turn host reads it, after each of these for the first; then by a unit that locks the card's attempts, as the engine's does.
///
/// Expected behavior:
/// - that of the turn 1 is leaving since 2 s and 7 µs, after both marks;
/// - that of the turn 2 is leaving since 4 s, and that of the turn 3 is claimed and stopped at no time;
/// - the engine's unit reads the three so too.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_attempt_marked_as_stopped_stays_stopped_since_the_first_mark<S: Stores>(
    stores: &S,
) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    let orders = [1, 2, 3].map(|n| order(ORGANISATION, 1, n, 1));
    for order in &orders {
        handed_out(stores, &ours, number, order).await;
    }
    let [first, second, third] = orders.map(|order| order.attempt_ref());

    let mut met = Vec::new();
    for since in [at(2, 7), at(3, 0)] {
        mark(stores, &ours, first, since).await;
        met.push(read(stores, &ours, first).await);
    }
    stop(stores, &ours, number, second, at(4, 0)).await;
    mark(stores, &ours, second, at(5, 0)).await;
    met.push(read(stores, &ours, second).await);
    met.push(read(stores, &ours, third).await);
    let by_the_engine = attempts_in(stores, &ours, card(1)).await;

    let leaving = |since| (Attempt::Leaving, Some(since));
    let runs = (Attempt::Claimed, None);
    let last = [leaving(at(2, 7)), leaving(at(4, 0)), runs];
    let hosts_read = [leaving(at(2, 7)), last[0], last[1], runs].map(Some);
    assert_eq!(met, hosts_read);
    let read: Vec<_> = by_the_engine
        .iter()
        .map(|kept| (kept.is, kept.stopped))
        .collect();
    assert_eq!(read, last);
}

/// A mark that comes in a unit of another organisation than the store's, or of none, is misused by the attempts' side's one sentence for it; so is one of an attempt that the unit has not locked alone, that is not there or that no pool claimed; and none of them marks an attempt of either organisation.
///
/// Scenario: `acme` and `beta` each claim the attempt 1 of their card 1's turn 1, and `acme` offers that of the turn 2. `acme`'s store is handed a unit of `beta` and one bound to none. Fresh units of `acme`'s then each mark one attempt: that of the turn 1 with nothing locked and with it shared, its attempt 2, which is not there, once that was locked as none, and that of the turn 2 once locked. Last, that of the turn 1 is read in each organisation.
///
/// Expected behavior:
/// - each of the first two is `Misused` of [`NOT_THE_ATTEMPTS_ORGANISATIONS`], the whole failure compared;
/// - each of the other four is `Misused`;
/// - each organisation's is claimed, and stopped at no time.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_mark_out_of_its_organisation_or_of_the_units_order_is_misused<S: Stores>(
    stores: &S,
) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let number = engine(stores, at(0, 0)).await;
    let ours = order(ORGANISATION, 1, 1, 1);
    handed_out(stores, &acme, number, &ours).await;
    handed_out(stores, &beta, number, &order(OTHER, 1, 1, 1)).await;
    let offered = order(ORGANISATION, 1, 2, 1);
    assert!(offer(stores, &acme, number, at(1, 0), &offered).await);
    let (hosts, attempt) = (stores.hosts_of(&acme), ours.attempt_ref());
    let since = at(2, 0);

    let mut apart = Vec::new();
    for unit in [stores.begin_for_a_host(&beta).await, stores.unbound().await] {
        apart.push(hosts.mark_stopped(unit, attempt, since).await.err());
    }
    let unit = stores.begin_for_a_host(&acme).await;
    let mut met = vec![hosts.mark_stopped(unit, attempt, since).await.err()];
    let unit = stores.begin_for_a_host(&acme).await;
    let (unit, _) = sure(hosts.share_attempt(unit, attempt).await, "share_attempt");
    met.push(hosts.mark_stopped(unit, attempt, since).await.err());
    let missing = order(ORGANISATION, 1, 1, 2).attempt_ref();
    for attempt in [missing, offered.attempt_ref()] {
        let unit = stores.begin_for_a_host(&acme).await;
        let (unit, _) = sure(hosts.lock_attempt(unit, attempt).await, "lock_attempt");
        met.push(hosts.mark_stopped(unit, attempt, since).await.err());
    }

    let refused = Some(Failure::Misused(NOT_THE_ATTEMPTS_ORGANISATIONS));
    assert_eq!(apart, [refused.clone(), refused]);
    let cases: Vec<_> = met.iter().map(|met| case(met.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 4], "{met:?}");
    let runs = Some((Attempt::Claimed, None));
    let in_acme = read(stores, &acme, attempt).await;
    let in_beta = read(stores, &beta, attempt).await;
    assert_eq!([in_acme, in_beta], [runs, runs]);
}
