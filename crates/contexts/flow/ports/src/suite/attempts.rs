// SPDX-License-Identifier: Apache-2.0
//! The clauses of the attempts of a card's turns: a turn has one at a time, an offer (of an attempt) is removed whole, a claimed attempt that is stopped stands and says since when, one whose claim lapsed stands with no stop, and a second unit waits for the lock of a card's attempts, and holds those that it then reads; and where an offer goes. Those of the signature beside an attempt's work order are in `signed`, those of one attempt that a turn host's request shares in `shared`, those of what a turn host reports in `reported`, those of what of it is told as heard in `heard`, those of the mark that a report answered to stop leaves in `marked`, and those of what is read of a card for whoever asks why it waits in `unlogged`.

pub(super) mod heard;
pub(super) mod marked;
pub(super) mod reported;
pub(super) mod shared;
mod signed;
pub(super) mod unlogged;

use flow_domain::{Attempt, KeptAttempt, Pool, Slots};
use wire::Time;
use wire::access::OrganisationId;
use wire::board::Seq;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, a_pause, at, attempts_in, by_token, card, engine, offer, order,
    organisation, queued, ready, seq, sure, turn,
};
use crate::{Attempts, OfferTo, Store};

pub use signed::{
    an_offer_is_found_once_its_engine_signed_it, an_order_written_anew_has_no_signature,
    the_cards_of_the_offers_that_no_engine_signed_are_read_once_by_their_ids,
};

/// Returns the attempt that `order(card, turn, attempt)` names, which is as `is` says, stopped since `stopped`, and heard of at 1 s, the time of its offer, where a pool claimed it.
fn kept(names: (u8, u32, u32), is: Attempt, stopped: Option<Time>) -> KeptAttempt {
    let order = order(ORGANISATION, names.0, names.1, names.2);
    KeptAttempt {
        attempt: order.attempt_ref(),
        is,
        heard: match is {
            Attempt::Offered => None,
            Attempt::Claimed | Attempt::Started | Attempt::Leaving => Some(at(1, 0)),
        },
        stopped,
        spent: None,
    }
}

/// A turn has one attempt at a time: a next one is kept only once the one before is removed, whatever its number, beside the attempts of the card's other turns and of other cards; and a unit dropped keeps and removes none.
///
/// Scenario: units at 1 s keep as offered the attempt 1 of the card 1's turn 1, then the same again, then the attempt 2 of that turn, then the attempt 1 of the card's turn 4294967295, which is the greatest number that a turn has, and then the attempt 1 of the card 2's turn 1. A unit at 2 s keeps an attempt of the card 3 and is dropped, and another removes that of the card 1's turn 1 and is dropped. The attempts of each card are read. Then a unit at 3 s removes the attempt of the card 1's turn 1, the attempts of the cards 1 and 2 are read, and the attempt 2 of that turn is kept.
///
/// Expected behavior:
/// - the attempt 1 again and the attempt 2 are each answered as none while the attempt 1 stands, and the attempt 2 is kept once it is removed; each other is kept;
/// - each card's attempts read as offered, by their turn, the card 1's first as its attempt 1; and the card 3 has none;
/// - once it is removed, the card 1 has the attempt of its other turn alone, until the attempt 2 is kept, and the card 2 has its own still.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_turn_has_one_attempt_at_a_time<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let attempts = stores.attempts();
    let number = engine(stores, at(0, 0)).await;
    let last = u32::MAX;

    let mut made = Vec::new();
    for (card, turn, attempt) in [(1, 1, 1), (1, 1, 1), (1, 1, 2), (1, last, 1), (2, 1, 1)] {
        let order = order(ORGANISATION, card, turn, attempt);
        made.push(offer(stores, &ours, number, at(1, 0), &order).await);
    }
    let unit = ready(stores, &ours, at(2, 0), number, card(3)).await;
    let dropped = order(ORGANISATION, 3, 1, 1);
    drop(sure(
        attempts
            .keep_offer(unit, &dropped, at(2, 0), queued(0, at(2, 0)))
            .await,
        "keep_offer",
    ));
    let unit = ready(stores, &ours, at(2, 0), number, card(1)).await;
    drop(sure(
        attempts.remove_offer(unit, card(1), turn(1)).await,
        "remove_offer",
    ));
    let mut read = Vec::new();
    for n in [1, 2, 3] {
        read.push(attempts_in(stores, &ours, card(n)).await);
    }
    let unit = ready(stores, &ours, at(3, 0), number, card(1)).await;
    let removed = attempts.remove_offer(unit, card(1), turn(1)).await;
    stores.finish(sure(removed, "remove_offer")).await;
    for n in [1, 2] {
        read.push(attempts_in(stores, &ours, card(n)).await);
    }
    let next = order(ORGANISATION, 1, 1, 2);
    made.push(offer(stores, &ours, number, at(3, 0), &next).await);
    read.push(attempts_in(stores, &ours, card(1)).await);

    let offered = |names| kept(names, Attempt::Offered, None);
    assert_eq!(made, [true, false, false, true, true, true]);
    assert_eq!(
        read,
        [
            vec![offered((1, 1, 1)), offered((1, last, 1))],
            vec![offered((2, 1, 1))],
            vec![],
            vec![offered((1, last, 1))],
            vec![offered((2, 1, 1))],
            vec![offered((1, 1, 2)), offered((1, last, 1))],
        ]
    );
}

/// A claimed attempt that is stopped stands, leaving, and says since when, to the microsecond, and no attempt of another turn of the card, or of another card's, is stopped with it; the next attempt of its turn is not kept beside it.
///
/// Scenario: the attempts of the card 1's turns 1 and 2 and of the card 2's turn 1 are kept as offered at 1 s, and a pool claims all three. A unit at 2 s and 7 µs stops that of the card 1's turn 1. The card 1's attempts are read before, and both cards' after. A unit at 3 s stops that of the card 1's turn 1 again, and the card 1's are read. Last, the attempt 2 of the card 1's turn 1 is kept at 4 s, and that of its turn 2.
///
/// Expected behavior:
/// - the card 1's read as claimed at first, and stopped at no time;
/// - after it, that of its turn 1 is leaving, stopped since 2 s and 7 µs, and that of its turn 2 and the card 2's are claimed still, and stopped at no time;
/// - after the second stop, that of its turn 1 is stopped since 3 s, and that of its turn 2 is as it was;
/// - each attempt 2 is answered as none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_stopped_attempt_stands_and_says_since_when<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    for (c, n) in [(1, 1), (1, 2), (2, 1)] {
        let order = order(ORGANISATION, c, n, 1);
        assert!(offer(stores, &ours, number, at(1, 0), &order).await);
        stores.take_attempt(&ours, card(c), turn(n)).await;
    }

    let before = attempts_in(stores, &ours, card(1)).await;
    let mut after = Vec::new();
    for since in [at(2, 7), at(3, 0)] {
        let unit = ready(stores, &ours, since, number, card(1)).await;
        let stopped = stores
            .attempts()
            .keep_stopped(unit, card(1), turn(1), since)
            .await;
        stores.finish(sure(stopped, "keep_stopped")).await;
        after.push(attempts_in(stores, &ours, card(1)).await);
    }
    let beside = attempts_in(stores, &ours, card(2)).await;
    let mut next = Vec::new();
    for n in [1, 2] {
        let order = order(ORGANISATION, 1, n, 2);
        next.push(offer(stores, &ours, number, at(4, 0), &order).await);
    }

    let claimed = |c, n| kept((c, n, 1), Attempt::Claimed, None);
    assert_eq!(before, [claimed(1, 1), claimed(1, 2)]);
    let leaving = |since| kept((1, 1, 1), Attempt::Leaving, Some(since));
    assert_eq!(
        after,
        [at(2, 7), at(3, 0)].map(|since| vec![leaving(since), claimed(1, 2)])
    );
    assert_eq!(beside, [claimed(2, 1)]);
    assert_eq!(next, [false, false]);
}

/// A claimed attempt whose claim lapsed stands, leaving, heard of when it last was and stopped at no time, and no attempt of another turn of the card lapses with it; a stop after it says since when, and leaves it lapsed; and the next attempt of its turn is not kept beside it.
///
/// Scenario: the attempts of the card 1's turns 1 and 2 are kept as offered at 1 s, and a pool claims both. A unit at 2 s and 7 µs keeps that the claim of the first lapsed, and is dropped; another keeps it, and is kept. One at 3 s stops that attempt. The card's attempts are read after each of the three. Last, the attempt 2 of the turn 1 is kept at 4 s.
///
/// Expected behavior:
/// - after the unit dropped, both are claimed;
/// - after the second, that of the turn 1 is leaving, stopped at no time, and that of the turn 2 is claimed still;
/// - after the stop, that of the turn 1 is leaving, stopped since 3 s, and that of the turn 2 is as it was; each is heard of at 1 s throughout;
/// - the attempt 2 is answered as none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_attempt_whose_claim_lapsed_stands_and_is_stopped_at_no_time<S: Stores>(stores: &S) {
    let (ours, attempts) = (organisation(ORGANISATION), stores.attempts());
    let number = engine(stores, at(0, 0)).await;
    for n in [1, 2] {
        let order = order(ORGANISATION, 1, n, 1);
        assert!(offer(stores, &ours, number, at(1, 0), &order).await);
        stores.take_attempt(&ours, card(1), turn(n)).await;
    }

    let mut read = Vec::new();
    for kept in [false, true] {
        let unit = ready(stores, &ours, at(2, 7), number, card(1)).await;
        let lapsed = attempts.keep_lapsed(unit, card(1), turn(1), at(2, 7)).await;
        let unit = sure(lapsed, "keep_lapsed");
        if kept {
            stores.finish(unit).await;
        } else {
            drop(unit);
        }
        read.push(attempts_in(stores, &ours, card(1)).await);
    }
    let unit = ready(stores, &ours, at(3, 0), number, card(1)).await;
    let stopped = attempts
        .keep_stopped(unit, card(1), turn(1), at(3, 0))
        .await;
    stores.finish(sure(stopped, "keep_stopped")).await;
    read.push(attempts_in(stores, &ours, card(1)).await);
    let next = order(ORGANISATION, 1, 1, 2);
    let next = offer(stores, &ours, number, at(4, 0), &next).await;

    let second = kept((1, 2, 1), Attempt::Claimed, None);
    let first = |is, stopped| vec![kept((1, 1, 1), is, stopped), second];
    assert_eq!(
        read,
        [
            first(Attempt::Claimed, None),
            first(Attempt::Leaving, None),
            first(Attempt::Leaving, Some(at(3, 0))),
        ]
    );
    assert!(!next);
}

/// A unit that locks a card's attempts that another holds waits until the other ends, though the other has written nothing, and then reads what it kept, an attempt that it offered in the place of the one that it removed among it, and holds what it reads; and it does not wait for a unit that holds another card's.
///
/// Scenario: the attempts of the card 1's and the card 2's turn 1 are kept as offered. A unit locks the card 1's attempts, and writes nothing; a unit locks the card 2's, and reads them; a third is asked to lock the card 1's, and once it waits, the first is fenced, removes the attempt and is kept. Then a unit locks the card 2's attempts; another is asked to lock them, and once it waits, the first is fenced, removes the attempt 1, keeps the attempt 2 of the turn as offered and is kept. While the unit that waited is open, a last one is asked to lock the card 2's, and once it waits, the one before it ends.
///
/// Expected behavior:
/// - the unit of the card 2 reads its attempt, while the first holds the card 1's;
/// - the third waits, which the store's tests see, for the first's lock alone;
/// - it then reads that the card 1 has no attempt;
/// - the unit that waited for the card 2's reads the attempt 2, alone, as offered;
/// - the last waits for that unit, which so holds the attempt 2 locked, and then reads the same.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_second_unit_waits_for_the_lock_of_a_cards_attempts<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let (attempts, other) = (stores.attempts(), stores.attempts());
    let number = engine(stores, at(0, 0)).await;
    for n in [1, 2] {
        let order = order(ORGANISATION, n, 1, 1);
        assert!(offer(stores, &ours, number, at(1, 0), &order).await);
    }

    let unit = stores.begin(at(2, 0)).await;
    let (holding, _) = sure(attempts.lock_attempts(unit, card(1)).await, "lock_attempts");
    let beside = attempts_in(stores, &ours, card(2)).await;
    let second = stores.begin(at(3, 0)).await;
    let (locked, ()) = stores
        .both(other.lock_attempts(second, card(1)), async {
            stores.waiting().await;
            let unit = sure(stores.store().fence(holding, number).await, "fence");
            let removed = attempts.remove_offer(unit, card(1), turn(1)).await;
            stores.finish(sure(removed, "remove_offer")).await;
        })
        .await;
    let (_, read) = sure(locked, "lock_attempts");

    assert_eq!(beside, [kept((2, 1, 1), Attempt::Offered, None)]);
    assert_eq!(read, []);

    let unit = stores.begin(at(4, 0)).await;
    let (holding, _) = sure(attempts.lock_attempts(unit, card(2)).await, "lock_attempts");
    let second = stores.begin(at(5, 0)).await;
    let next = order(ORGANISATION, 2, 1, 2);
    let (locked, ()) = stores
        .both(other.lock_attempts(second, card(2)), async {
            stores.waiting().await;
            let unit = sure(stores.store().fence(holding, number).await, "fence");
            let removed = attempts.remove_offer(unit, card(2), turn(1)).await;
            let unit = sure(removed, "remove_offer");
            let since = at(4, 0);
            let offered = attempts.keep_offer(unit, &next, since, queued(0, since));
            let unit = sure(offered.await, "keep_offer").ok_or("kept already");
            stores.finish(sure(unit, "keep_offer")).await;
        })
        .await;
    let (waited, read) = sure(locked, "lock_attempts");
    let offered = [kept((2, 1, 2), Attempt::Offered, None)];
    assert_eq!(read, offered);

    let last = stores.begin(at(6, 0)).await;
    let (locked, ()) = stores
        .both(attempts.lock_attempts(last, card(2)), async {
            stores.waiting().await;
            stores.finish(waited).await;
        })
        .await;
    let (_, read) = sure(locked, "lock_attempts");
    assert_eq!(read, offered);
}

/// An offer (of an attempt) goes to the organisation's default pool, the first one made, whatever its id and its slots, and is told them; to none while the organisation is paused, which is answered before the pools are asked, with the line of the pause beside it, or where it has no pool; and another organisation's pools and pause change nothing of it.
///
/// Scenario: `beta` makes the pool `zeta`. Where an offer goes, and the line by which the organisation is paused, are read in `acme` as it is; once `acme` is paused by the line 41; once it has made, paused still, the pool `main` with no slot of a build and three of an investigation, and then the pool `alpha` with two of a build; and once it is resumed. They are read in `beta` while `acme` is paused, and last.
///
/// Expected behavior:
/// - `acme`'s goes nowhere for want of a pool, then nowhere twice for its pause, and then to `main`, with its slots; the line is 41 while it is paused, and none before and after;
/// - `beta`'s goes to `zeta`, with its slots, each time, and no line pauses it.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_offer_goes_to_the_first_pool_made_unless_the_organisation_is_paused<S: Stores>(
    stores: &S,
) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let zeta = by_token("zeta", 1);
    let main = Pool {
        slots: Slots {
            build: 0,
            investigate: 3,
        },
        ..by_token("main", 0)
    };
    stores.make_pool(&beta, &zeta).await;

    let mut ours = vec![goes(stores, &acme).await];
    stores.make_pause(&acme, Some(&a_pause())).await;
    ours.push(goes(stores, &acme).await);
    stores.make_pool(&acme, &main).await;
    stores.make_pool(&acme, &by_token("alpha", 2)).await;
    ours.push(goes(stores, &acme).await);
    let mut theirs = vec![goes(stores, &beta).await];
    stores.make_pause(&acme, None).await;
    ours.push(goes(stores, &acme).await);
    theirs.push(goes(stores, &beta).await);

    let to = |Pool {
                  id,
                  slots,
                  proof: _,
              }| (OfferTo::Pool { id, slots }, None);
    let paused = (OfferTo::Paused, Some(seq(41)));
    let none = (OfferTo::NoPool, None);
    assert_eq!(ours, [none, paused.clone(), paused, to(main)]);
    assert_eq!(theirs, vec![to(zeta); 2]);
}

/// Returns where an offer (of an attempt) goes in the organisation `id`, and the line by which it is paused, as a unit that writes nothing reads them.
async fn goes<S: Stores>(stores: &S, id: &OrganisationId) -> (OfferTo, Option<Seq>) {
    let unit = stores.begin_in(id.clone(), at(9, 0)).await;
    let attempts = stores.attempts_of(id);
    let (unit, to) = sure(attempts.offer_to(unit).await, "offer_to");
    (to, sure(attempts.pause_line(unit).await, "pause_line").1)
}
