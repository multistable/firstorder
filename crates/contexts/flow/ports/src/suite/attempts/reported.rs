// SPDX-License-Identifier: Apache-2.0
//! The clauses of what a turn host reports: a report is kept on its attempt beside those before it, and read with the attempt by the engine and by its pool too; a unit that locks an attempt alone waits for each that holds it, and each waits for it; each organisation's are its own; and a call out of the unit's order is misused.

use flow_domain::{Attempt, KeptAttempt};
use wire::Time;
use wire::access::OrganisationId;
use wire::flow::{AttemptRef, Doing, ReportCall, Spend, UsdMicros};

use super::shared::handed_out;
use crate::suite::Stores;
use crate::suite::claims::locking_claims;
use crate::suite::given::{
    ORGANISATION, OTHER, at, attempts_in, by_token, card, case, engine, keep, offer, order,
    organisation, sure,
};
use crate::{Failure, NOT_THE_ATTEMPTS_ORGANISATIONS, Pools, Store, TurnHosts};

/// A unit of the store under test.
type Unit<S> = <<S as Stores>::Store as Store>::Unit;

/// What the store says of an attempt that a report changes: where it is, when its claim was last heard of, and what it had spent at its last report, in millionths of a US dollar.
type Says = Option<(Attempt, Option<Time>, Option<i64>)>;

/// Returns what `kept` says of an attempt that a report changes.
fn says(kept: Option<&KeptAttempt>) -> Says {
    kept.map(|kept| (kept.is, kept.heard, kept.spent.map(Into::into)))
}

/// Returns a report of an attempt that has spent `spent` millionths of a US dollar, and does `doing` now, where it says it.
fn a_report(doing: Option<&str>, spent: u64) -> ReportCall {
    let doing = doing.map(|doing| sure(Doing::try_from(doing.to_owned()), "what a turn does"));
    let usd_micros = sure(UsdMicros::new(spent).ok_or("too much"), "an amount");
    ReportCall {
        doing,
        spend: Spend { usd_micros },
    }
}

/// Returns a unit of the organisation `id` that locks `attempt` alone, as a turn host's report does, with what it reads of it.
async fn alone<S: Stores>(stores: &S, id: &OrganisationId, attempt: AttemptRef) -> (Unit<S>, Says) {
    let unit = stores.begin_for_a_host(id).await;
    let locked = stores.hosts_of(id).lock_attempt(unit, attempt).await;
    let (unit, kept) = sure(locked, "lock_attempt");
    (unit, says(kept.as_ref()))
}

/// Returns `unit`, which locks `attempt` of the organisation `id` alone, once it keeps `report` of it as made at `made`.
async fn reported<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    unit: Unit<S>,
    attempt: AttemptRef,
    report: &ReportCall,
    made: Time,
) -> Unit<S> {
    let hosts = stores.hosts_of(id);
    let kept = hosts.keep_report(unit, attempt, report, made).await;
    sure(kept, "keep_report")
}

/// Returns what a unit of the organisation `id` that shares `attempt` reads of it; the unit writes nothing, and ends here.
async fn read<S: Stores>(stores: &S, id: &OrganisationId, attempt: AttemptRef) -> Says {
    let unit = stores.begin_for_a_host(id).await;
    let shared = stores.hosts_of(id).share_attempt(unit, attempt).await;
    let (unit, kept) = sure(shared, "share_attempt");
    stores.finish(unit).await;
    says(kept.as_ref())
}

/// A report is kept on its attempt: what the attempt has spent, in the place of what the last report said, and that its claim was heard of as the report was made; its attempt is started from the first on, for the engine as for its turn host; it changes no other attempt; and a unit that is dropped keeps none.
///
/// Scenario: the attempts of the card 1's turns 1 and 2 are claimed at 1 s. The first reports at 2 s and 7 µs what it does and that it spent 5, and at 3 s that it spent 9, with nothing of what it does; then a report of 4 s that it spent 11 is made in a unit that is dropped. Both attempts are read before the first of these and after each; and last, by a unit that locks the card's attempts, as the engine's does.
///
/// Expected behavior:
/// - the first is claimed, has reported nothing and was heard of at 1 s; then it is started, has spent 5 and was heard of at 2 s and 7 µs, then 9 at 3 s, and that still after the unit that was dropped;
/// - the second is each time as it was claimed;
/// - the engine's unit reads the two as they were read last.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_report_is_kept_on_its_attempt_beside_those_before_it<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    let both = [1, 2].map(|n| order(ORGANISATION, 1, n, 1));
    for order in &both {
        handed_out(stores, &ours, number, order).await;
    }
    let [first, second] = both.map(|order| order.attempt_ref());

    let mut met = vec![(
        read(stores, &ours, first).await,
        read(stores, &ours, second).await,
    )];
    for (report, made, is_kept) in [
        (a_report(Some("Reading the order."), 5), at(2, 7), true),
        (a_report(None, 9), at(3, 0), true),
        (a_report(Some("Running the tests."), 11), at(4, 0), false),
    ] {
        let (unit, _) = alone(stores, &ours, first).await;
        let unit = reported(stores, &ours, unit, first, &report, made).await;
        if is_kept {
            stores.finish(unit).await;
        } else {
            drop(unit);
        }
        met.push((
            read(stores, &ours, first).await,
            read(stores, &ours, second).await,
        ));
    }
    let by_the_engine = attempts_in(stores, &ours, card(1)).await;

    let reported = |heard, spent| Some((Attempt::Started, Some(heard), Some(spent)));
    let other = Some((Attempt::Claimed, Some(at(1, 0)), None));
    let last = reported(at(3, 0), 9);
    assert_eq!(
        met,
        [
            (other, other),
            (reported(at(2, 7), 5), other),
            (last, other),
            (last, other),
        ]
    );
    let read: Vec<_> = by_the_engine.iter().map(|kept| says(Some(kept))).collect();
    assert_eq!(read, [last, other]);
}

/// What a turn host reported of an attempt is read with its claim: that the attempt started, when its claim was last heard of and what it had spent; and an attempt that reported nothing is claimed yet, so that a pool tells one that was heard to run from one that never did.
///
/// Scenario: the pool `default` is kept, and the attempts of the cards 1 and 2 are offered to it at 1 s and claimed. The card 1's turn host reports at 2 s that it spent 5. A unit locks the pool and what it claimed.
///
/// Expected behavior:
/// - the card 1's is started, was heard of at 2 s and has spent 5;
/// - the card 2's is claimed, was heard of at 1 s and has said no spend.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn what_an_attempt_reported_is_read_with_its_claim<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    keep(stores, &ours, &by_token("default", 9)).await;
    let [first, second] = [1, 2].map(|n| order(ORGANISATION, n, 1, 1));
    for order in [&first, &second] {
        stores.make_offer(order, at(1, 0)).await;
        stores.take_attempt(&ours, order.card, order.turn).await;
    }

    let attempt = first.attempt_ref();
    let (unit, _) = alone(stores, &ours, attempt).await;
    let five = a_report(None, 5);
    let unit = reported(stores, &ours, unit, attempt, &five, at(2, 0)).await;
    stores.finish(unit).await;
    let (_, claimed) = locking_claims(stores, &ours, at(3, 0)).await;

    let read: Vec<_> = claimed
        .iter()
        .map(|claimed| (claimed.kept.attempt, says(Some(&claimed.kept))))
        .collect();
    let started = Some((Attempt::Started, Some(at(2, 0)), Some(5)));
    let silent = Some((Attempt::Claimed, Some(at(1, 0)), None));
    assert_eq!(read, [(attempt, started), (second.attempt_ref(), silent)]);
}

/// A unit that locks an attempt alone waits for one that shares it and for another that locks it alone, and one that shares it waits for it; and each then reads what the one that it waited for kept, so that no report is made on what another is changing.
///
/// Scenario: the attempt 1 of the card 1's turn 1 is claimed. A unit shares it; a second is asked to lock it alone, and once it waits the first is let go. The second reports that it spent 5 at 2 s, and before that is kept a third is asked to lock it alone; once it waits, the second is kept. The third reports 9 at 3 s, and before that is kept a fourth is asked to share it; once it waits, the third is kept.
///
/// Expected behavior:
/// - the second, the third and the fourth each wait, which the store's tests see;
/// - the second reads that nothing was reported, the third that 5 was spent, and the fourth 9.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_that_locks_an_attempt_alone_waits_for_each_that_holds_it<S: Stores>(
    stores: &S,
) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    let first = order(ORGANISATION, 1, 1, 1);
    let attempt = first.attempt_ref();
    handed_out(stores, &ours, number, &first).await;
    let let_go = |unit| async {
        stores.waiting().await;
        stores.finish(unit).await;
    };

    let unit = stores.begin_for_a_host(&ours).await;
    let shared = stores.hosts_of(&ours).share_attempt(unit, attempt).await;
    let (sharing, _) = sure(shared, "share_attempt");
    let locking = alone(stores, &ours, attempt);
    let ((unit, second), ()) = stores.both(locking, let_go(sharing)).await;
    let five = a_report(None, 5);
    let unit = reported(stores, &ours, unit, attempt, &five, at(2, 0)).await;
    let locking = alone(stores, &ours, attempt);
    let ((unit, third), ()) = stores.both(locking, let_go(unit)).await;
    let nine = a_report(None, 9);
    let unit = reported(stores, &ours, unit, attempt, &nine, at(3, 0)).await;
    let sharing = read(stores, &ours, attempt);
    let (fourth, ()) = stores.both(sharing, let_go(unit)).await;

    assert_eq!(
        [second, third, fourth],
        [
            Some((Attempt::Claimed, Some(at(1, 0)), None)),
            Some((Attempt::Started, Some(at(2, 0)), Some(5))),
            Some((Attempt::Started, Some(at(3, 0)), Some(9))),
        ]
    );
}

/// One card's id and one turn's number name an attempt in each of two organisations: a report of the one changes nothing of the other, and finds none that the other alone has; and a unit that is not bound to the store's organisation is misused by each call, by the attempts' side's one sentence for it.
///
/// Scenario: `acme` and `beta` each claim the attempt 1 of their card 1's turn 1 at 1 s, and `beta` alone that of the turn 2. `acme`'s of the turn 1 reports at 2 s that it spent 5; then `acme` locks an attempt of the turn 2. `acme`'s store is then handed a unit of `beta`, and one bound to none, for the lock of an attempt alone and for a report.
///
/// Expected behavior:
/// - `acme`'s of the turn 1 has spent 5, `beta`'s has reported nothing, and `acme` finds none of the turn 2;
/// - each of the four calls is `Misused` of [`NOT_THE_ATTEMPTS_ORGANISATIONS`], the whole failure compared.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_report_is_kept_in_its_own_organisation_alone<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let number = engine(stores, at(0, 0)).await;
    let ours = order(ORGANISATION, 1, 1, 1);
    handed_out(stores, &acme, number, &ours).await;
    let second = order(OTHER, 1, 2, 1);
    for order in [&order(OTHER, 1, 1, 1), &second] {
        handed_out(stores, &beta, number, order).await;
    }
    let (attempt, five) = (ours.attempt_ref(), a_report(None, 5));

    let (unit, _) = alone(stores, &acme, attempt).await;
    let unit = reported(stores, &acme, unit, attempt, &five, at(2, 0)).await;
    stores.finish(unit).await;
    let (unit, missing) = alone(stores, &acme, second.attempt_ref()).await;
    drop(unit);
    let met = [
        read(stores, &acme, attempt).await,
        read(stores, &beta, attempt).await,
        missing,
    ];
    let hosts = stores.hosts_of(&acme);
    let mut refused = Vec::new();
    for bound in [true, false] {
        let begun = || async {
            if bound {
                stores.begin_for_a_host(&beta).await
            } else {
                stores.unbound().await
            }
        };
        refused.push(hosts.lock_attempt(begun().await, attempt).await.err());
        let kept = hosts.keep_report(begun().await, attempt, &five, at(3, 0));
        refused.push(kept.await.err());
    }

    assert_eq!(
        met,
        [
            Some((Attempt::Started, Some(at(2, 0)), Some(5))),
            Some((Attempt::Claimed, Some(at(1, 0)), None)),
            None,
        ]
    );
    let misused = Some(Failure::Misused(NOT_THE_ATTEMPTS_ORGANISATIONS));
    assert_eq!(refused, vec![misused; 4]);
}

/// The lock of an attempt alone out of the unit's order, as after the attempt was shared, and a report of an attempt that the unit has not locked alone, or that no pool claimed, are `Misused`, so that no unit shares an attempt first and then changes it; and the order that the port states is not.
///
/// Scenario: the attempts of the card 1's turns 1 and 2 are claimed, and that of the turn 3 is offered. Fresh units each make one call: that of the turn 1 locked alone after it was shared, after that of the turn 2 was locked alone, and after the organisation's row; that of the turn 1 shared, and its order read, once it was locked alone; and a report of that of the turn 1 with nothing locked and with it shared, of its attempt 2, which is not there, once that was locked as none, and of that of the turn 3 once locked. Last, one unit locks those of the turns 1 and 2 alone, reports of each and shares the organisation's row.
///
/// Expected behavior:
/// - each call but the last unit's is `Misused`;
/// - each call of the last unit is done.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_report_out_of_the_units_order_is_misused<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    let claimed = [1, 2].map(|n| order(ORGANISATION, 1, n, 1));
    for order in &claimed {
        handed_out(stores, &ours, number, order).await;
    }
    let offered = order(ORGANISATION, 1, 3, 1);
    assert!(offer(stores, &ours, number, at(1, 0), &offered).await);
    let [first, second] = claimed.map(|order| order.attempt_ref());
    let missing = order(ORGANISATION, 1, 1, 2).attempt_ref();
    let (hosts, five) = (stores.hosts_of(&ours), a_report(None, 5));
    let sharing = || async {
        let unit = stores.begin_for_a_host(&ours).await;
        sure(hosts.share_attempt(unit, first).await, "share_attempt").0
    };
    let locking =
        |attempt| async move { alone(stores, &organisation(ORGANISATION), attempt).await.0 };

    let mut met = vec![
        hosts.lock_attempt(sharing().await, first).await.err(),
        hosts.lock_attempt(locking(second).await, first).await.err(),
    ];
    let unit = stores.begin_for_a_host(&ours).await;
    let shared = stores.pools_of(&ours).share_organisation(unit).await;
    let (unit, _) = sure(shared, "share_organisation");
    met.push(hosts.lock_attempt(unit, first).await.err());
    met.push(hosts.share_attempt(locking(first).await, first).await.err());
    met.push(hosts.work_order(locking(first).await, first).await.err());
    for (unit, attempt) in [
        (stores.begin_for_a_host(&ours).await, first),
        (sharing().await, first),
    ] {
        let kept = hosts.keep_report(unit, attempt, &five, at(2, 0)).await;
        met.push(kept.err());
    }
    for attempt in [missing, offered.attempt_ref()] {
        let kept = hosts.keep_report(locking(attempt).await, attempt, &five, at(2, 0));
        met.push(kept.await.err());
    }

    let mut unit = locking(first).await;
    let locked = hosts.lock_attempt(unit, second).await;
    unit = sure(locked, "lock_attempt").0;
    for attempt in [first, second] {
        unit = reported(stores, &ours, unit, attempt, &five, at(2, 0)).await;
    }
    let shared = stores.pools_of(&ours).share_organisation(unit).await;
    stores.finish(sure(shared, "share_organisation").0).await;

    let cases: Vec<_> = met.iter().map(|met| case(met.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 9], "{met:?}");
}
