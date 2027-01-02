// SPDX-License-Identifier: Apache-2.0
//! The clauses of the units that keep attempts: each organisation's are its own, a unit bound to another or to none is misused, and so is a call out of the unit's order.

use flow_domain::Attempt;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, attempts_in, card, case, engine, fenced, offer, order, organisation,
    queued, ready, signed, sure, turn,
};
use crate::{Attempts, Failure, NOT_THE_ATTEMPTS_ORGANISATIONS, Store};

/// One card's id and one turn's number name an attempt in each of two organisations: what is done of the one changes nothing of the other.
///
/// Scenario: `acme` keeps as offered the attempt 1 of the turns 1 and 2 of its card 1, and `beta` the attempt 2 of the same turns of its own; a pool of each claims that of its turn 2, so that where an attempt is tells the two organisations' apart in nothing. `acme` removes that of its turn 1 at 2 s, and stops that of its turn 2; `beta` does the same of its own at 3 s. The card 1's attempts are read in each organisation after `acme`'s two, and after `beta`'s.
///
/// Expected behavior:
/// - each organisation keeps its own two;
/// - after `acme`'s, `acme` has that of its turn 2 alone, leaving since 2 s, and `beta`'s are as they were: offered, and claimed;
/// - after `beta`'s, `beta` has that of its turn 2 alone, leaving since 3 s, and `acme`'s is as it was.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn one_turn_has_an_attempt_in_each_of_two_organisations_apart<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let number = engine(stores, at(0, 0)).await;
    for (id, attempt) in [(&acme, 1), (&beta, 2)] {
        for n in [1, 2] {
            let order = order(id.as_str(), 1, n, attempt);
            assert!(offer(stores, id, number, at(1, 0), &order).await);
        }
        stores.take_attempt(id, card(1), turn(2)).await;
    }

    let mut read = Vec::new();
    for (id, time) in [(&acme, at(2, 0)), (&beta, at(3, 0))] {
        let attempts = stores.attempts_of(id);
        let unit = ready(stores, id, time, number, card(1)).await;
        let unit = attempts.remove_offer(unit, card(1), turn(1)).await;
        let unit = sure(unit, "remove_offer");
        let unit = attempts.keep_stopped(unit, card(1), turn(2), time).await;
        stores.finish(sure(unit, "keep_stopped")).await;
        for id in [&acme, &beta] {
            let kept = attempts_in(stores, id, card(1)).await;
            let said = kept.iter().map(|kept| {
                let numbers = (kept.attempt.turn, kept.attempt.attempt.get().get());
                (numbers, kept.is, kept.stopped)
            });
            read.push(said.collect::<Vec<_>>());
        }
    }

    let ours = vec![((turn(2), 1), Attempt::Leaving, Some(at(2, 0)))];
    let theirs = vec![
        ((turn(1), 2), Attempt::Offered, None),
        ((turn(2), 2), Attempt::Claimed, None),
    ];
    let stopped = vec![((turn(2), 2), Attempt::Leaving, Some(at(3, 0)))];
    assert_eq!(read, [ours.clone(), theirs, ours, stopped]);
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of the attempts' side, by the port's one sentence for it, and keeps nothing.
///
/// Scenario: `acme` and `beta` each keep as offered the attempt of their card 1's turn 1, and a pool of each claims that of their turn 2. `acme`'s store is handed a unit of `beta` for each of its twelve calls, then a unit bound to none for each: to lock the card 1's attempts, to say where an offer goes and by which line the organisation is paused, to read the card's offer, to read the cards whose offers are not signed, to keep one of the turn 3 as offered, to keep the priority of that of the turn 1's card, to keep a signature of it and to remove it, to stop that of the turn 2, to keep that its claim lapsed and to remove that as gone. None of the units took a lock, so that seven of the calls would refuse one for its order too, were its organisation not asked first. Last, each organisation's attempts are read.
///
/// Expected behavior:
/// - each of the twenty-four calls is `Misused` of [`NOT_THE_ATTEMPTS_ORGANISATIONS`], the whole failure compared, so that a refusal for the unit's order is no answer;
/// - each organisation has its two attempts, as they were.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_that_is_not_the_attempts_organisations_is_misused<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let number = engine(stores, at(0, 0)).await;
    for id in [&acme, &beta] {
        for n in [1, 2] {
            let order = order(id.as_str(), 1, n, 1);
            assert!(offer(stores, id, number, at(1, 0), &order).await);
        }
        stores.take_attempt(id, card(1), turn(2)).await;
    }
    let attempts = stores.attempts_of(&acme);
    let third = order(ORGANISATION, 1, 3, 1);
    let first = signed(&order(ORGANISATION, 1, 1, 1));

    let mut met = Vec::new();
    for bound in [true, false] {
        let begun = || async {
            if bound {
                stores.begin_in(beta.clone(), at(2, 0)).await
            } else {
                stores.unbound().await
            }
        };
        let (card, since) = (card(1), at(2, 0));
        let asked = queued(1, since);
        met.push(attempts.lock_attempts(begun().await, card).await.err());
        met.push(attempts.offer_to(begun().await).await.err());
        met.push(attempts.pause_line(begun().await).await.err());
        met.push(attempts.offer_of(begun().await, card).await.err());
        met.push(attempts.unsigned(begun().await).await.err());
        let offered = order(ORGANISATION, 1, 1, 1).attempt_ref();
        let written = attempts.keep_signature(begun().await, offered, &first);
        met.push(written.await.err());
        let moved = attempts.keep_priority(begun().await, offered, asked.priority);
        met.push(moved.await.err());
        let kept = attempts.keep_offer(begun().await, &third, since, asked);
        met.push(kept.await.err());
        met.push(
            attempts
                .remove_offer(begun().await, card, turn(1))
                .await
                .err(),
        );
        let stopped = attempts.keep_stopped(begun().await, card, turn(2), since);
        met.push(stopped.await.err());
        let lapsed = attempts.keep_lapsed(begun().await, card, turn(2), since);
        met.push(lapsed.await.err());
        let gone = order(ORGANISATION, 1, 2, 1).attempt_ref();
        met.push(attempts.remove_gone(begun().await, gone).await.err());
    }
    let mut read = Vec::new();
    for id in [&acme, &beta] {
        let kept = attempts_in(stores, id, card(1)).await;
        read.push(kept.iter().map(|kept| kept.is).collect::<Vec<_>>());
    }

    let refused = Some(Failure::Misused(NOT_THE_ATTEMPTS_ORGANISATIONS));
    assert_eq!(met, vec![refused; 24]);
    assert_eq!(read, vec![vec![Attempt::Offered, Attempt::Claimed]; 2]);
}

/// A call of the attempts' side out of the unit's order, or of what the store does not keep so, is `Misused`, and the order that the port states is not.
///
/// Scenario: the attempts of the card 1's turns 1 and 2 are kept as offered, and a pool claims that of the turn 2. Fresh units each make one call out of order: of the seven that write, the one that keeps an offer, the one that keeps its card's priority, the one that keeps its signature, the one that withdraws it, the one that keeps an attempt as stopped or the one that keeps that a claim lapsed, and not the one that removes an attempt as gone, which `an_attempt_that_is_gone_is_removed_by_its_number` makes, in a unit fenced with no lock of a card's attempts, then in one fenced with the lock of the card 2's alone, then in one that locked the card 1's with no fence; the lock of the card 1's attempts after that of the card 2's, and after the fence. Fresh units that locked the card 1's and are fenced then each ask what the store does not keep so: `beta`'s work order kept, the claimed attempt removed, one of no turn removed, the offered one stopped and lapsed, and one of no turn stopped and lapsed. Last, one unit locks the card 1's attempts, twice, then the card 2's, is fenced, removes that of the turn 1, keeps its attempt 2 as offered, its card's priority and its signature, stops that of the turn 2 and keeps that its claim lapsed.
///
/// Expected behavior:
/// - each call but the last unit's is `Misused`;
/// - each call of the last unit is done.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_call_of_the_attempts_out_of_order_is_misused<S: Stores>(stores: &S) {
    let (ours, attempts) = (organisation(ORGANISATION), stores.attempts());
    let number = engine(stores, at(0, 0)).await;
    for n in [1, 2] {
        let order = order(ORGANISATION, 1, n, 1);
        assert!(offer(stores, &ours, number, at(1, 0), &order).await);
    }
    stores.take_attempt(&ours, card(1), turn(2)).await;
    let (time, third) = (at(2, 0), order(ORGANISATION, 1, 3, 1));
    let asked = queued(1, time);
    let [first, next] = [1, 2].map(|n| order(ORGANISATION, 1, 1, n));
    let [first_signed, next_signed] = [&first, &next].map(signed);
    let locked = |n| {
        let attempts = &attempts;
        async move {
            let unit = stores.begin(at(2, 0)).await;
            sure(attempts.lock_attempts(unit, card(n)).await, "lock_attempts").0
        }
    };
    let whole = || ready(stores, &ours, at(2, 0), number, card(1));

    let mut met = Vec::new();
    for made in [0, 1, 2] {
        let begun = || async {
            match made {
                0 => fenced(stores, at(2, 0), number).await,
                1 => ready(stores, &ours, at(2, 0), number, card(2)).await,
                _ => locked(1).await,
            }
        };
        let kept = attempts.keep_offer(begun().await, &third, time, asked);
        met.push(kept.await.err());
        let (unit, first) = (begun().await, first.attempt_ref());
        let moved = attempts.keep_priority(unit, first, asked.priority);
        met.push(moved.await.err());
        let written = attempts.keep_signature(begun().await, first, &first_signed);
        met.push(written.await.err());
        let removed = attempts.remove_offer(begun().await, card(1), turn(1));
        met.push(removed.await.err());
        let stopped = attempts.keep_stopped(begun().await, card(1), turn(2), time);
        met.push(stopped.await.err());
        let lapsed = attempts.keep_lapsed(begun().await, card(1), turn(2), time);
        met.push(lapsed.await.err());
    }
    met.push(attempts.lock_attempts(locked(2).await, card(1)).await.err());
    let unit = fenced(stores, at(2, 0), number).await;
    met.push(attempts.lock_attempts(unit, card(1)).await.err());
    let theirs = order(OTHER, 1, 3, 1);
    let kept = attempts.keep_offer(whole().await, &theirs, time, asked);
    met.push(kept.await.err());
    for n in [2, 3] {
        let removed = attempts.remove_offer(whole().await, card(1), turn(n));
        met.push(removed.await.err());
    }
    for n in [1, 3] {
        let stopped = attempts.keep_stopped(whole().await, card(1), turn(n), time);
        met.push(stopped.await.err());
        let lapsed = attempts.keep_lapsed(whole().await, card(1), turn(n), time);
        met.push(lapsed.await.err());
    }

    let mut unit = stores.begin(time).await;
    for n in [1, 1, 2] {
        unit = sure(attempts.lock_attempts(unit, card(n)).await, "lock_attempts").0;
    }
    let unit = sure(stores.store().fence(unit, number).await, "fence");
    let unit = attempts.remove_offer(unit, card(1), turn(1)).await;
    let unit = attempts
        .keep_offer(sure(unit, "remove_offer"), &next, time, asked)
        .await;
    let unit = sure(sure(unit, "keep_offer").ok_or("kept already"), "keep_offer");
    let moved = attempts.keep_priority(unit, next.attempt_ref(), asked.priority);
    let unit = sure(moved.await, "keep_priority");
    let written = attempts.keep_signature(unit, next.attempt_ref(), &next_signed);
    let unit = sure(written.await, "keep_signature");
    let unit = attempts.keep_stopped(unit, card(1), turn(2), time).await;
    let unit = sure(unit, "keep_stopped");
    let unit = attempts.keep_lapsed(unit, card(1), turn(2), time).await;
    stores.finish(sure(unit, "keep_lapsed")).await;

    let cases: Vec<_> = met.iter().map(|met| case(met.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 27], "{met:?}");
}
