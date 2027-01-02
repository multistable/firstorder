// SPDX-License-Identifier: Apache-2.0
//! The clauses of what the engine has taken: how far it has taken each organisation's arrivals, how often it failed to take one, and the attempt that it removes once it is known to be gone.

use std::num::NonZeroU64;

use flow_domain::Attempt;
use wire::flow::AttemptRef;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, attempts_in, card, case, engine, fenced_in, kept_in, offer, order,
    organisation, queued, ready, seq, sure, taken, turn,
};
use crate::{Attempts, Cell, Place, Store};

/// How far the engine has taken an organisation's arrivals is kept beside how far it has followed its log, each moving without the other; it moves only forward, in a fenced unit, and is each organisation's own; and a unit dropped keeps nothing of it.
///
/// Scenario: a lease is claimed at 0 s. A unit of `acme` at 1 s reads what is taken, which needs no fence, is fenced, and keeps the arrival 2 as the last taken. One at 2 s follows its log to the line 3. One of `beta` at 3 s keeps the arrival 7. Units of `acme` at 4 s then keep the arrival 2 again, and the arrival 1, and one that nothing fenced the arrival 3; and one keeps the arrival 9 and is dropped. The cell's side reads every place, and each organisation what it has taken.
///
/// Expected behavior:
/// - `acme` has taken none at first;
/// - the arrival 2 again, the arrival 1, and the unit that is not fenced are each `Misused`;
/// - `acme`'s place is the line 3 and the arrival 2, and `beta`'s the arrival 7 and no line.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn what_the_engine_has_taken_moves_only_forward_beside_what_it_followed<S: Stores>(
    stores: &S,
) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let (ours, theirs) = (stores.store_of(&acme), stores.store_of(&beta));
    let number = engine(stores, at(0, 0)).await;

    let unit = stores.begin_in(acme.clone(), at(1, 0)).await;
    let (unit, before) = sure(ours.taken(unit).await, "taken");
    let unit = sure(ours.fence(unit, number).await, "fence");
    let unit = sure(ours.take_to(unit, taken(2)).await, "take_to");
    stores.finish(unit).await;
    let unit = fenced_in(stores, &acme, at(2, 0), number).await;
    let followed = ours.mark_due(unit, &[card(1)], at(2, 0), seq(3)).await;
    stores.finish(sure(followed, "mark_due")).await;
    let unit = fenced_in(stores, &beta, at(3, 0), number).await;
    let unit = sure(theirs.take_to(unit, taken(7)).await, "take_to");
    stores.finish(unit).await;
    let mut met = Vec::new();
    for n in [2, 1] {
        let unit = fenced_in(stores, &acme, at(4, 0), number).await;
        met.push(ours.take_to(unit, taken(n)).await.err());
    }
    let unfenced = stores.begin_in(acme.clone(), at(4, 0)).await;
    met.push(ours.take_to(unfenced, taken(3)).await.err());
    let unit = fenced_in(stores, &acme, at(4, 0), number).await;
    drop(sure(ours.take_to(unit, taken(9)).await, "take_to"));
    let places = sure(stores.cell(at(5, 0)).places().await, "places");
    let mut read = Vec::new();
    for id in [&acme, &beta] {
        let unit = stores.begin_in(id.clone(), at(5, 0)).await;
        read.push(sure(stores.store_of(id).taken(unit).await, "taken").1);
    }
    let (line, _) = kept_in(stores, &beta, at(5, 0), number, &[]).await;

    assert_eq!(before, None);
    let cases: Vec<_> = met.iter().map(|met| case(met.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 3], "{met:?}");
    let place = |followed, n| Place {
        followed,
        taken: Some(taken(n)),
    };
    assert_eq!(
        places,
        [(acme, place(Some(seq(3)), 2)), (beta, place(None, 7))]
    );
    assert_eq!(read, [Some(taken(2)), Some(taken(7))]);
    assert_eq!(line, None);
}

/// The failures of one arrival are counted one after another, and another arrival's begin at one again; the count is each organisation's own, moves nothing that is taken or followed, and a unit dropped counts none.
///
/// Scenario: a lease is claimed at 0 s. Units of `acme` count a failure of the arrival 2 twice, once more in a unit that is dropped, and once more; then one of the arrival 3, and one of the arrival 2 again. One of `beta` counts one of its arrival 2. A unit of `acme` that nothing fenced counts one. The cell's side reads every place.
///
/// Expected behavior:
/// - `acme`'s counts are 1, 2, 3 in the unit dropped, 3 again, then 1, and 1; and `beta`'s is 1;
/// - the unit that is not fenced is `Misused`;
/// - no organisation has a place.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_failures_of_one_arrival_are_counted_until_another_fails<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let number = engine(stores, at(0, 0)).await;

    let mut counts = Vec::new();
    for (id, n, kept) in [
        (&acme, 2, true),
        (&acme, 2, true),
        (&acme, 2, false),
        (&acme, 2, true),
        (&beta, 2, true),
        (&acme, 3, true),
        (&acme, 2, true),
    ] {
        let unit = fenced_in(stores, id, at(1, 0), number).await;
        let counted = stores.store_of(id).count_failure(unit, arrival(n)).await;
        let (unit, count) = sure(counted, "count_failure");
        counts.push(count);
        if kept {
            stores.finish(unit).await;
        }
    }
    let unfenced = stores.begin_in(acme.clone(), at(2, 0)).await;
    let store = stores.store_of(&acme);
    let misused = store.count_failure(unfenced, arrival(2)).await.err();
    let places = sure(stores.cell(at(3, 0)).places().await, "places");

    assert_eq!(counts, [1, 2, 3, 3, 1, 1, 1]);
    assert_eq!(case(misused.as_ref()), Some("Misused"), "{misused:?}");
    assert_eq!(places, []);
}

/// Returns the number of the arrival `n`, which is not 0.
fn arrival(n: u64) -> NonZeroU64 {
    sure(NonZeroU64::new(n).ok_or("zero"), "an arrival's number")
}

/// A claimed attempt that is known to be gone is removed, by its card, its turn and its number, whether or not it was stopped, and the turn's next is then kept; an attempt of another number, one that no pool claimed, and another organisation's stay, and a unit dropped removes none.
///
/// Scenario: `acme` and `beta` each keep as offered the attempt 1 of their card 1's turns 1 and 2, and a pool of each claims that of their turn 1. Units of `acme` at 2 s are asked to remove the attempt 2 of the turn 1, and the attempt 1 of the turn 2; one that has not locked the card's attempts, and one that is not fenced, the attempt 1 of the turn 1; and one removes that and is dropped. A unit at 3 s stops it, and one at 4 s removes it and keeps the attempt 2 of the turn as offered. The card 1's attempts are read before that last unit, and in each organisation after it.
///
/// Expected behavior:
/// - each of the first four is `Misused`;
/// - before the last unit `acme` has its two, the first leaving; after it, the attempt 2 of the turn 1 and the attempt 1 of the turn 2, each offered;
/// - `beta`'s are as they were: claimed, and offered.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_attempt_that_is_gone_is_removed_by_its_number<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let attempts = stores.attempts_of(&acme);
    let number = engine(stores, at(0, 0)).await;
    for id in [&acme, &beta] {
        for n in [1, 2] {
            let order = order(id.as_str(), 1, n, 1);
            assert!(offer(stores, id, number, at(1, 0), &order).await);
        }
        stores.take_attempt(id, card(1), turn(1)).await;
    }
    let named = |n, a| -> AttemptRef { order(ORGANISATION, 1, n, a).attempt_ref() };
    let whole = |seconds| ready(stores, &acme, at(seconds, 0), number, card(1));

    let mut met = Vec::new();
    for (n, a) in [(1, 2), (2, 1)] {
        met.push(
            attempts
                .remove_gone(whole(2).await, named(n, a))
                .await
                .err(),
        );
    }
    let unlocked = fenced_in(stores, &acme, at(2, 0), number).await;
    met.push(attempts.remove_gone(unlocked, named(1, 1)).await.err());
    let unit = stores.begin_in(acme.clone(), at(2, 0)).await;
    let (unfenced, _) = sure(attempts.lock_attempts(unit, card(1)).await, "lock_attempts");
    met.push(attempts.remove_gone(unfenced, named(1, 1)).await.err());
    let removed = attempts.remove_gone(whole(2).await, named(1, 1)).await;
    drop(sure(removed, "remove_gone"));
    let stopped = attempts
        .keep_stopped(whole(3).await, card(1), turn(1), at(3, 0))
        .await;
    stores.finish(sure(stopped, "keep_stopped")).await;
    let mut read = vec![attempts_in(stores, &acme, card(1)).await];
    let removed = attempts.remove_gone(whole(4).await, named(1, 1)).await;
    let next = order(ORGANISATION, 1, 1, 2);
    let offered = attempts
        .keep_offer(
            sure(removed, "remove_gone"),
            &next,
            at(4, 0),
            queued(0, at(4, 0)),
        )
        .await;
    let unit = sure(
        sure(offered, "keep_offer").ok_or("kept already"),
        "keep_offer",
    );
    stores.finish(unit).await;
    for id in [&acme, &beta] {
        read.push(attempts_in(stores, id, card(1)).await);
    }

    let cases: Vec<_> = met.iter().map(|met| case(met.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 4], "{met:?}");
    let said: Vec<Vec<_>> = read
        .iter()
        .map(|kept| kept.iter().map(|kept| (kept.attempt, kept.is)).collect())
        .collect();
    assert_eq!(
        said,
        [
            [
                (named(1, 1), Attempt::Leaving),
                (named(2, 1), Attempt::Offered)
            ],
            [
                (named(1, 2), Attempt::Offered),
                (named(2, 1), Attempt::Offered)
            ],
            [
                (named(1, 1), Attempt::Claimed),
                (named(2, 1), Attempt::Offered)
            ],
        ]
    );
}
