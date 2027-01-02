// SPDX-License-Identifier: Apache-2.0
//! The clauses of the signature that an engine keeps beside a work order: no claim finds an offer (of an attempt) before it, each reads the order's own text, an order written anew has none until it is signed again, and the cards whose offers have none are read.

use wire::access::OrganisationId;
use wire::flow::{SignedOrder, WorkOrder};

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, active, at, by_token, card, case, engine, found, keep, offer, order,
    organisation, pool_id, queued, ready, runner, signed, sure, turn,
};
use crate::{Attempts, ClaimedOrder, KeptOffer, Pools};

/// The pool that the suite's work orders name.
const POOL: &str = "default";

/// Returns `order`'s offer (of an attempt) as the store keeps it, offered at 1 s, when its turn asked, its card of no priority, and signed where `by` is a signature of it.
fn kept(order: &WorkOrder, by: Option<&SignedOrder>) -> KeptOffer {
    KeptOffer {
        order: order.clone(),
        text: signed(order).text,
        offered: at(1, 0),
        queued: queued(0, at(1, 0)),
        is_signed: by.is_some(),
    }
}

/// Returns what the suite's organisation's pool finds and is handed: whether it could claim an offer (of an attempt), and the work order of each that a unit at 9 s then finds and claims, which keeps nothing.
async fn handed<S: Stores>(stores: &S) -> (bool, Vec<ClaimedOrder>) {
    let (pools, pool) = (stores.pools(), by_token(POOL, 9));
    let one = runner("one", "a").id;
    let could = sure(pools.could_claim(&pool.id).await, "could_claim");
    let unit = stores.begin(at(9, 0)).await;
    let (unit, _) = sure(pools.lock_pool(unit, &pool.id).await, "lock_pool");
    let (unit, _) = sure(pools.lock_claims(unit, &pool.id).await, "lock_claims");
    let (mut unit, found) = found(&pools, unit, &pool.id, pool.slots).await;
    let mut orders = Vec::new();
    for attempt in found {
        let claim = pools.keep_claim(unit, &pool.id, attempt, &one, at(9, 0));
        let order;
        (unit, order) = sure(claim.await, "keep_claim");
        orders.push(order);
    }
    (could, orders)
}

/// Returns the offer (of an attempt) of the card 1 that the suite's organisation keeps, as a unit that writes nothing reads it.
async fn offered<S: Stores>(stores: &S) -> Option<KeptOffer> {
    let unit = stores.begin(at(9, 0)).await;
    sure(stores.attempts().offer_of(unit, card(1)).await, "offer_of").1
}

/// An offer (of an attempt) is found by no claim until the engine keeps a signature of its work order's own text; it is then handed with that text, byte for byte, and with what signed it; and nothing else is kept as signed.
///
/// Scenario: the pool `default` is kept, with the runner `one` as its active one, and the engine offers it the attempt 1 of the card 1's first turn at 1 s. The offer is read, and the pool asks and claims, in a unit that keeps nothing. A unit at 2 s is asked to keep a signature of the same order written with a space after it, and another one of the order of the card's attempt 2. A last unit keeps one of the order's own text, and both are asked again. Then a pool claims the attempt, and the offer is read.
///
/// Expected behavior:
/// - before, the offer reads as it was made, with no signature, and its pool could claim none and finds none;
/// - each of the two others is `Misused`;
/// - after, it reads as signed, its pool could claim it, and is handed the order and what was signed;
/// - once it is claimed, the card has no offer.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_offer_is_found_once_its_engine_signed_it<S: Stores>(stores: &S) {
    let (ours, attempts) = (organisation(ORGANISATION), stores.attempts());
    let number = engine(stores, at(0, 0)).await;
    keep(stores, &ours, &by_token(POOL, 9)).await;
    active(stores, &ours, POOL, &runner("one", "a"), at(0, 0)).await;
    let first = order(ORGANISATION, 1, 1, 1);
    assert!(offer(stores, &ours, number, at(1, 0), &first).await);
    let (own, next) = (signed(&first), order(ORGANISATION, 1, 1, 2));
    let spaced = SignedOrder {
        text: format!("{} ", own.text),
        ..own.clone()
    };

    let before = (offered(stores).await, handed(stores).await);
    let mut met = Vec::new();
    for (attempt, other) in [(&first, &spaced), (&next, &signed(&next))] {
        let unit = ready(stores, &ours, at(2, 0), number, card(1)).await;
        let written = attempts.keep_signature(unit, attempt.attempt_ref(), other);
        met.push(written.await.err());
    }
    let unit = ready(stores, &ours, at(2, 0), number, card(1)).await;
    let written = attempts.keep_signature(unit, first.attempt_ref(), &own);
    stores.finish(sure(written.await, "keep_signature")).await;
    let after = (offered(stores).await, handed(stores).await);
    stores.take_attempt(&ours, card(1), first.turn).await;
    let claimed = offered(stores).await;

    assert_eq!(before, (Some(kept(&first, None)), (false, vec![])));
    let cases: Vec<_> = met.iter().map(|met| case(met.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 2], "{met:?}");
    let (could, orders) = after.1;
    assert_eq!((after.0, could), (Some(kept(&first, Some(&own))), true));
    let handed = orders.into_iter();
    let handed: Vec<_> = handed
        .map(|one| (one.order.read().ok(), one.signed))
        .collect();
    assert_eq!(handed, [(Some(first), Some(own))]);
    assert_eq!(claimed, None);
}

/// A work order that is written anew, by a unit that removes the one that stands and keeps the other in its place, has no signature until it is signed itself, though the one before had one; and it was offered when that one was. Of a card's offers (of an attempt), the last turn's is read.
///
/// Scenario: the attempt 1 of the card 1's turn 1 is kept as offered at 1 s, and signed. A unit at 5 s removes it and keeps the same attempt as offered at 1 s, by an order whose last time is 60 s later, and reads the offer before it is kept. Then the attempt 1 of the card's turn 2 is kept as offered too, and the offer is read.
///
/// Expected behavior:
/// - the unit, and what is read after it, find the new order, offered at 1 s, with no signature, and its pool could claim none;
/// - with that of the turn 2 kept, that is the one read.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_order_written_anew_has_no_signature<S: Stores>(stores: &S) {
    let (ours, attempts) = (organisation(ORGANISATION), stores.attempts());
    let number = engine(stores, at(0, 0)).await;
    keep(stores, &ours, &by_token(POOL, 9)).await;
    let (first, second) = (order(ORGANISATION, 1, 1, 1), order(ORGANISATION, 1, 2, 1));
    stores.make_offer(&first, at(1, 0)).await;
    let mut anew = first.clone();
    anew.not_after = first.not_after.plus_seconds(60);

    let before = offered(stores).await;
    let unit = ready(stores, &ours, at(5, 0), number, card(1)).await;
    let removed = attempts.remove_offer(unit, card(1), first.turn).await;
    let unit = sure(removed, "remove_offer");
    let written = attempts.keep_offer(unit, &anew, at(1, 0), queued(0, at(1, 0)));
    let unit = sure(written.await, "keep_offer").ok_or("kept already");
    let read = attempts.offer_of(sure(unit, "keep_offer"), card(1)).await;
    let (unit, within) = sure(read, "offer_of");
    stores.finish(unit).await;
    let after = offered(stores).await;
    let could = sure(stores.pools().could_claim(&pool_id(POOL)).await, "could");
    assert!(offer(stores, &ours, number, at(1, 0), &second).await);

    let own = signed(&first);
    assert_eq!(before, Some(kept(&first, Some(&own))));
    assert_eq!([within, after], [(); 2].map(|()| Some(kept(&anew, None))));
    assert!(!could);
    assert_eq!(offered(stores).await, Some(kept(&second, None)));
}

/// The cards of an organisation whose offers (of an attempt) no pool claimed and no engine signed are read once each, by their ids: none whose offer is signed, none whose attempt a pool claimed, as a release before the signature had it, and no other organisation's.
///
/// Scenario: the engine offers, in this order and with no signature, the attempts of the cards 3, 1, 2 and 4 of `acme`, and of the card 1 the next turn's too; and that of the card 5 of `beta`. That of the card 2 is signed, and a pool claims that of the card 4. A unit of each organisation reads its cards, and once more in `acme` after the card 1's last offer is signed.
///
/// Expected behavior:
/// - `acme` has the cards 1 and 3, and `beta` the card 5;
/// - `acme` has the two still, since the card 1's first offer has no signature.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_cards_of_the_offers_that_no_engine_signed_are_read_once_by_their_ids<S: Stores>(
    stores: &S,
) {
    let (acme, beta) = (organisation(ORGANISATION), organisation("beta"));
    let number = engine(stores, at(0, 0)).await;
    for (id, n, of) in [
        (&acme, 3, 1),
        (&acme, 1, 1),
        (&acme, 1, 2),
        (&acme, 2, 1),
        (&acme, 4, 1),
        (&beta, 5, 1),
    ] {
        let order = order(id.as_str(), n, of, 1);
        assert!(offer(stores, id, number, at(1, 0), &order).await);
    }
    let sign = async |n, of| {
        let order = order(ORGANISATION, n, of, 1);
        let unit = ready(stores, &acme, at(2, 0), number, card(n)).await;
        let (attempts, own) = (stores.attempts(), signed(&order));
        let written = attempts.keep_signature(unit, order.attempt_ref(), &own);
        stores.finish(sure(written.await, "keep_signature")).await;
    };
    let read = async |id: &OrganisationId| {
        let unit = stores.begin_in(id.clone(), at(3, 0)).await;
        let attempts = stores.attempts_of(id);
        sure(attempts.unsigned(unit).await, "unsigned").1
    };
    sign(2, 1).await;
    stores.take_attempt(&acme, card(4), turn(1)).await;

    let before = (read(&acme).await, read(&beta).await);
    sign(1, 2).await;
    let after = read(&acme).await;

    let ours = vec![card(1), card(3)];
    assert_eq!(before, (ours.clone(), vec![card(5)]));
    assert_eq!(after, ours);
}
