// SPDX-License-Identifier: Apache-2.0
//! The clauses of what is told as heard of what a turn host reports: each report until the attempt's claim lapses, and none of an attempt that was asked to go before its first; that a call of the attempt's pool tells nothing of it; and since when its reports say what the turn does.

use flow_domain::{KeptDoing, LeaseNumber, Reported, Unlogged};
use wire::Time;
use wire::access::OrganisationId;
use wire::flow::{AttemptRef, Doing};

use super::reported::{a_report, alone, reported};
use super::shared::{handed_out, stop};
use crate::suite::Stores;
use crate::suite::claims::locking_claims;
use crate::suite::given::{
    ORGANISATION, at, by_token, engine, keep, order, organisation, pool_id, ready, sure,
};
use crate::{Attempts, Pools, Readers};

/// The first of the two things that the clauses' turns do.
const READS: &str = "Reading the order.";

/// The second.
const RUNS: &str = "Running the tests.";

/// Keeps a report of `attempt` of the organisation `id`, made at `made`, that its turn does `doing`, where it says that, in a unit of its own, as a turn host's is.
async fn reports<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    attempt: AttemptRef,
    doing: Option<&str>,
    made: Time,
) {
    let (unit, _) = alone(stores, id, attempt).await;
    let unit = reported(stores, id, unit, attempt, &a_report(doing, 5), made).await;
    stores.finish(unit).await;
}

/// Keeps that the claim of `attempt` of the organisation `id` lapsed at `since`, in a unit of the engine's of that time.
async fn lapse<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    number: LeaseNumber,
    attempt: AttemptRef,
    since: Time,
) {
    let unit = ready(stores, id, since, number, attempt.card).await;
    let attempts = stores.attempts_of(id);
    let lapsed = attempts.keep_lapsed(unit, attempt.card, attempt.turn, since);
    stores.finish(sure(lapsed.await, "keep_lapsed")).await;
}

/// Returns what is unlogged of the card of `attempt` of the organisation `id`, as a unit of its reader's reads it.
async fn read<S: Stores>(stores: &S, id: &OrganisationId, attempt: AttemptRef) -> Unlogged {
    let unit = stores.begin_for_a_host(id).await;
    let read = stores.readers_of(id).unlogged(unit, attempt.card).await;
    let (unit, unlogged) = sure(read, "unlogged");
    stores.finish(unit).await;
    unlogged
}

/// Returns that the last report came at `last`, and that the reports say that the turn does `says` since `since`.
fn heard(last: Time, says: &str, since: Time) -> Reported {
    let says = sure(Doing::try_from(says.to_owned()), "what a turn does");
    Reported {
        at: last,
        doing: Some(KeptDoing { says, since }),
    }
}

/// What a turn host reports is told as heard, by the time of its last report and with what the turn does, until the attempt's claim lapses: a stop that comes once it was heard changes nothing of that, and a report that comes once the claim lapsed is not told.
///
/// Scenario: the attempts of the cards 1 and 2 are claimed at 1 s. Each reports at 2 s that it reads the order, and at 3 s and 7 µs, with nothing of what it does. At 4 s the engine stops the first, and keeps that the claim of the second lapsed. Each reports at 5 s that it runs the tests. What is unlogged of each card is read after each of the four.
///
/// Expected behavior:
/// - the first is told as it reported last, at 2 s, at 3 s and 7 µs, and still so once it was stopped; and then at 5 s, as running the tests since then;
/// - the second is told as the first is until its claim lapsed, and then goes on being told as it was at 3 s and 7 µs, after its last report too.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_report_is_told_as_heard_until_its_claim_lapses<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    let both = [1, 2].map(|n| order(ORGANISATION, n, 1, 1));
    for order in &both {
        handed_out(stores, &ours, number, order).await;
    }
    let both = both.map(|order| order.attempt_ref());
    let [first, second] = both;
    let told = || async {
        let first = read(stores, &ours, first).await.reported;
        (first, read(stores, &ours, second).await.reported)
    };

    let mut met = Vec::new();
    for (doing, made) in [(Some(READS), at(2, 0)), (None, at(3, 7))] {
        for attempt in both {
            reports(stores, &ours, attempt, doing, made).await;
        }
        met.push(told().await);
    }
    stop(stores, &ours, number, first, at(4, 0)).await;
    lapse(stores, &ours, number, second, at(4, 0)).await;
    met.push(told().await);
    for attempt in both {
        reports(stores, &ours, attempt, Some(RUNS), at(5, 0)).await;
    }
    met.push(told().await);

    let reading = |last| Some(heard(last, READS, at(2, 0)));
    let last = reading(at(3, 7));
    assert_eq!(
        met,
        [
            (reading(at(2, 0)), reading(at(2, 0))),
            (last.clone(), last.clone()),
            (last.clone(), last.clone()),
            (Some(heard(at(5, 0), RUNS, at(5, 0))), last),
        ]
    );
}

/// An attempt that was asked to go before its first report is never told as heard, however often it reports after, while its claim is heard of by each of those reports all the same.
///
/// Scenario: the attempts of the cards 1 and 2 are claimed at 1 s. At 2 s the engine stops the first, and keeps that the claim of the second lapsed. Each reports at 3 s that it reads the order, and at 4 s that it runs the tests. What is unlogged of each card is read after each report.
///
/// Expected behavior:
/// - nothing is told as reported of either, after either report;
/// - the claim of each was heard of at 3 s, and then at 4 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_attempt_that_was_asked_to_go_before_it_was_heard_is_never_told_as_heard<
    S: Stores,
>(
    stores: &S,
) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    let both = [1, 2].map(|n| order(ORGANISATION, n, 1, 1));
    for order in &both {
        handed_out(stores, &ours, number, order).await;
    }
    let both = both.map(|order| order.attempt_ref());
    let [first, second] = both;
    stop(stores, &ours, number, first, at(2, 0)).await;
    lapse(stores, &ours, number, second, at(2, 0)).await;

    let mut met = Vec::new();
    for (doing, made) in [(READS, at(3, 0)), (RUNS, at(4, 0))] {
        for attempt in both {
            reports(stores, &ours, attempt, Some(doing), made).await;
            let unlogged = read(stores, &ours, attempt).await;
            let claims: Vec<_> = unlogged.kept.iter().map(|kept| kept.heard).collect();
            met.push((unlogged.reported, claims));
        }
    }

    let unheard = |claim| (None, vec![Some(claim)]);
    assert_eq!(
        met,
        [
            unheard(at(3, 0)),
            unheard(at(3, 0)),
            unheard(at(4, 0)),
            unheard(at(4, 0)),
        ]
    );
}

/// A call of an attempt's pool that lists it says that the pool holds it, and nothing of what its turn host reported: the attempt is told as heard at its last report still, and one that reported nothing is not told as heard.
///
/// Scenario: the pool `default` is kept, and the attempts of the cards 1 and 2 are offered to it at 1 s and claimed. The card 1's reports at 2 s that it reads the order. A call of the pool at 5 s lists both. What is unlogged of each card is read.
///
/// Expected behavior:
/// - the claim of each was heard of at 5 s;
/// - the card 1's is told as it reported at 2 s, and the card 2's as having reported nothing.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_call_of_its_pool_tells_nothing_of_what_an_attempt_reported<S: Stores>(stores: &S) {
    let (ours, id) = (organisation(ORGANISATION), pool_id("default"));
    keep(stores, &ours, &by_token("default", 9)).await;
    let both = [1, 2].map(|n| order(ORGANISATION, n, 1, 1));
    for order in &both {
        stores.make_offer(order, at(1, 0)).await;
        stores.take_attempt(&ours, order.card, order.turn).await;
    }
    let both = both.map(|order| order.attempt_ref());
    reports(stores, &ours, both[0], Some(READS), at(2, 0)).await;

    let (unit, _) = locking_claims(stores, &ours, at(5, 0)).await;
    let pools = stores.pools_of(&ours);
    let listed = pools.keep_listed(unit, &id, &both, at(5, 0)).await;
    stores.finish(sure(listed, "keep_listed")).await;
    let mut met = Vec::new();
    for attempt in both {
        let unlogged = read(stores, &ours, attempt).await;
        let claims: Vec<_> = unlogged.kept.iter().map(|kept| kept.heard).collect();
        met.push((claims, unlogged.reported));
    }

    let claims = vec![Some(at(5, 0))];
    assert_eq!(
        met,
        [
            (claims.clone(), Some(heard(at(2, 0), READS, at(2, 0)))),
            (claims, None),
        ]
    );
}

/// What a turn does is told since its reports say it in the same words: one that says them again, and one that says nothing of it, leave that time as it stood, and one that says others moves it.
///
/// Scenario: an attempt is claimed at 1 s. It reports at 2 s with nothing of what it does; at 3 s and 7 µs, and at 4 s, that it reads the order; at 5 s with nothing of it; at 6 s that it runs the tests; and at 7 s that it reads the order. What is unlogged of its card is read after each.
///
/// Expected behavior:
/// - after each, the last report is that one;
/// - after the first, nothing says what the turn does; after the next three it reads the order since 3 s and 7 µs; then it runs the tests since 6 s; and then it reads the order since 7 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn what_a_turn_does_is_told_since_its_reports_say_it_in_the_same_words<S: Stores>(
    stores: &S,
) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    let order = order(ORGANISATION, 1, 1, 1);
    handed_out(stores, &ours, number, &order).await;
    let attempt = order.attempt_ref();

    let mut met = Vec::new();
    for (doing, made) in [
        (None, at(2, 0)),
        (Some(READS), at(3, 7)),
        (Some(READS), at(4, 0)),
        (None, at(5, 0)),
        (Some(RUNS), at(6, 0)),
        (Some(READS), at(7, 0)),
    ] {
        reports(stores, &ours, attempt, doing, made).await;
        met.push(read(stores, &ours, attempt).await.reported);
    }

    let silent = Some(Reported {
        at: at(2, 0),
        doing: None,
    });
    assert_eq!(
        met,
        [
            silent,
            Some(heard(at(3, 7), READS, at(3, 7))),
            Some(heard(at(4, 0), READS, at(3, 7))),
            Some(heard(at(5, 0), READS, at(3, 7))),
            Some(heard(at(6, 0), RUNS, at(6, 0))),
            Some(heard(at(7, 0), READS, at(7, 0))),
        ]
    );
}
