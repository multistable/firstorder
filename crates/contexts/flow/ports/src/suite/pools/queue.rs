// SPDX-License-Identifier: Apache-2.0
//! The clauses of a pool's queue (of offers): what each offer (of an attempt) is ordered by is kept with it and read with the others of its pool, and its card's priority changes until a pool claims it. In which order they go is the domain's to say, and no store's.

use flow_domain::{LeaseNumber, Queued};
use wire::flow::{AttemptRef, WorkOrder};

use crate::suite::Stores;
use crate::suite::claims::locking_claims;
use crate::suite::given::{
    ORGANISATION, at, by_token, card, case, engine, keep, order, organisation, pool_id, queued,
    ready, signed, sure, turn,
};
use crate::{Attempts, KeptOffer, Pools, Queue};

/// The pool that the suite's work orders name.
const POOL: &str = "default";

/// Offers the attempt of each of `offers`, at 9 s, with what it is ordered by, and keeps its signature where `signs` names its card's number, each in a unit of its own, once the pool `default` is kept and a lease claimed, whose number it returns.
async fn offer_each<S: Stores>(
    stores: &S,
    offers: &[(&WorkOrder, Queued)],
    signs: &[u8],
) -> LeaseNumber {
    let (ours, attempts) = (organisation(ORGANISATION), stores.attempts());
    let number = engine(stores, at(0, 0)).await;
    keep(stores, &ours, &by_token(POOL, 9)).await;
    for (order, by) in offers {
        let unit = ready(stores, &ours, at(9, 0), number, order.card).await;
        let kept = attempts.keep_offer(unit, order, at(9, 0), *by).await;
        let mut unit = sure(sure(kept, "keep_offer").ok_or("kept already"), "keep_offer");
        if signs.iter().any(|n| card(*n) == order.card) {
            let own = signed(order);
            let written = attempts.keep_signature(unit, order.attempt_ref(), &own);
            unit = sure(written.await, "keep_signature");
        }
        stores.finish(unit).await;
    }
    number
}

/// Returns the queue (of offers) of the pool `default`, as a unit at 10 s that keeps nothing reads it.
async fn queue<S: Stores>(stores: &S) -> Queue {
    let (unit, _) = locking_claims(stores, &organisation(ORGANISATION), at(10, 0)).await;
    let read = stores.pools().queue(unit, &pool_id(POOL)).await;
    sure(read, "queue").1
}

/// Returns the offer (of an attempt) of the card 1, as a unit that keeps nothing reads it.
async fn offered<S: Stores>(stores: &S) -> Option<KeptOffer> {
    let unit = stores.begin(at(10, 0)).await;
    sure(stores.attempts().offer_of(unit, card(1)).await, "offer_of").1
}

/// An offer (of an attempt) is kept with its card's priority and when its turn asked, whenever it was offered, and a pool's queue (of offers) is each that waits for it and that its engine signed, with those two and the time of the read, and holds no lock of any.
///
/// Scenario: the pool `default` is kept, and five attempts are offered at 9 s: that of the card 1, of priority 1, whose turn asked at 1 s and 7 µs; of the card 2, of priority 4, whose turn asked at 9 s; and, each as the card 1's, of the card 3, for the pool `spare`; of the card 4, which is the one that no engine signs; and of the card 5, which a pool then claims. A unit at 10 s reads the queue of `default`, and while it is open another locks the card 1's attempts; last, the card 1's offer is read.
///
/// Expected behavior:
/// - the queue is the cards 1's and 2's offers, each with what it was kept with, read at 10 s;
/// - the other unit waits for no lock;
/// - the card 1's offer reads with the two that it was kept with, offered at 9 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn what_orders_an_offer_is_kept_with_it_and_read_as_its_queue<S: Stores>(stores: &S) {
    let (ours, attempts) = (organisation(ORGANISATION), stores.attempts());
    let [first, second, mut spare, unsigned, claimed] =
        [1, 2, 3, 4, 5].map(|n| order(ORGANISATION, n, 1, 1));
    spare.pool = pool_id("spare");
    let (urgent, least) = (queued(1, at(1, 7)), queued(4, at(9, 0)));
    let offers = [
        (&first, urgent),
        (&second, least),
        (&spare, urgent),
        (&unsigned, urgent),
        (&claimed, urgent),
    ];
    offer_each(stores, &offers, &[1, 2, 3, 5]).await;
    stores.take_attempt(&ours, card(5), turn(1)).await;

    let (unit, _) = locking_claims(stores, &ours, at(10, 0)).await;
    let read = stores.pools().queue(unit, &pool_id(POOL)).await;
    let (unit, read) = sure(read, "queue");
    let other = stores.begin(at(10, 0)).await;
    let locked = attempts.lock_attempts(other, card(1)).await;
    let locked = sure(locked, "lock_attempts").1.len();
    drop(unit);
    let offer = offered(stores).await;

    let waits = Queue {
        offers: vec![(first.attempt_ref(), urgent), (second.attempt_ref(), least)],
        at: at(10, 0),
    };
    assert_eq!(read, waits);
    assert_eq!(locked, 1);
    let offer = offer.map(|offer| (offer.offered, offer.queued));
    assert_eq!(offer, Some((at(9, 0), urgent)));
}

/// The priority of an offer (of an attempt) changes while it waits, and nothing else of it does; that of an attempt that a pool claimed, or that is not kept, is misused.
///
/// Scenario: the attempts of the cards 1 and 2, each of no priority and of a turn that asked at 1 s, are offered to the pool `default`, and signed, and a pool claims the card 2's. A unit keeps the card 1's priority as 1, and is dropped; another keeps it as 2. Three more then each ask to keep a priority: that of the card 2's attempt, of the attempt 2 of the card 1's turn, and of the card 3's, which has none. The queue (of offers) is read after each of the first two.
///
/// Expected behavior:
/// - the dropped unit changes nothing, and after the other the card 1's offer waits with priority 2, its turn asked at 1 s;
/// - its work order, its signature and when it was offered read as they did before;
/// - each of the last three is `Misused`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_priority_of_an_offer_changes_while_no_pool_claimed_it<S: Stores>(stores: &S) {
    let (ours, attempts) = (organisation(ORGANISATION), stores.attempts());
    let [first, second, none] = [1, 2, 3].map(|n| order(ORGANISATION, n, 1, 1));
    let (before, after) = (queued(0, at(1, 0)), queued(2, at(1, 0)));
    let offers = [(&first, before), (&second, before)];
    let number = offer_each(stores, &offers, &[1, 2]).await;
    stores.take_attempt(&ours, card(2), turn(1)).await;
    let keeping = async |attempt: AttemptRef, priority| {
        let unit = ready(stores, &ours, at(10, 0), number, attempt.card).await;
        let by = queued(priority, at(1, 0)).priority;
        attempts.keep_priority(unit, attempt, by).await
    };

    let was = offered(stores).await;
    let own = first.attempt_ref();
    drop(sure(keeping(own, 1).await, "keep_priority"));
    let mut read = vec![queue(stores).await.offers];
    let kept = sure(keeping(own, 2).await, "keep_priority");
    stores.finish(kept).await;
    read.push(queue(stores).await.offers);
    let is = offered(stores).await;
    let next = order(ORGANISATION, 1, 1, 2).attempt_ref();
    let mut met = Vec::new();
    for attempt in [second.attempt_ref(), next, none.attempt_ref()] {
        met.push(keeping(attempt, 1).await.err());
    }

    assert_eq!(read, [vec![(own, before)], vec![(own, after)]]);
    let moved = was.map(|was| KeptOffer {
        queued: after,
        ..was
    });
    assert_eq!(is, moved);
    assert!(is.is_some_and(|is| is.is_signed));
    let cases: Vec<_> = met.iter().map(|met| case(met.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 3], "{met:?}");
}
