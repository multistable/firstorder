// SPDX-License-Identifier: Apache-2.0
//! The clauses of since when a card's step has failed: kept beside its due time, one organisation's alone, left by what makes the card due, a line (of the log) or none, and cleared by a due time kept.

use flow_domain::LeaseNumber;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::CardId;

use crate::Store;
use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, card, engine, fenced, fenced_in, kept, nanoseconds_after,
    organisation, seq, sure,
};

/// A card keeps since when its step has failed, to the microsecond, beside when it is due: a card made due again keeps it, another organisation's card of the same id has none, and a unit dropped keeps nothing of it.
///
/// Scenario: a lease is claimed at 0 s, and a unit at 1 s keeps the card 2 due at 1 s; since when the card 1 has failed is read. A unit at 2 s keeps the card 1, of which nothing was kept, as failing since 999 nanoseconds after 2.000001 s and due at 12 s, and the card 2 as failing since 2 s and due at 30 s. A unit at 3 s makes the card 1 due at 3 s through the line 1, and the card 2 due at 20 s through no line. A unit at 4 s keeps the card 2 as failing since 4 s and due at 40 s, and is dropped.
///
/// Expected behavior:
/// - the card 1 has no such time before the unit at 2 s;
/// - once that unit is kept, the card 1 has failed since 2.000001 s and the card 2 since 2 s, and they are due at 12 s and 30 s; the other organisation's card 1 has no such time;
/// - at the end, the card 1 is due at 3 s and has still failed since 2.000001 s; the card 2 has still failed since 2 s, and is due at 20 s, as the dropped unit found it.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_card_keeps_since_when_it_failed_beside_when_it_is_due<S: Stores>(stores: &S) {
    let store = stores.store();
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let cards = [card(1), card(2)];
    let number = engine(stores, at(0, 0)).await;
    let unit = fenced(stores, at(1, 0), number).await;
    let made = store.keep_due(unit, card(2), Some(at(1, 0))).await;
    stores.finish(sure(made, "keep_due")).await;
    let before = since(stores, &acme, number, card(1)).await;

    let finer = nanoseconds_after(at(2, 1), 999);
    let unit = fenced(stores, at(2, 0), number).await;
    let unit = sure(
        store.keep_failing(unit, card(1), finer, at(12, 0)).await,
        "keep_failing",
    );
    let unit = sure(
        store.keep_failing(unit, card(2), at(2, 0), at(30, 0)).await,
        "keep_failing",
    );
    stores.finish(unit).await;
    let first = since(stores, &acme, number, card(1)).await;
    let second = since(stores, &acme, number, card(2)).await;
    let theirs = since(stores, &beta, number, card(1)).await;
    let (_, due) = kept(stores, at(2, 0), number, &cards).await;

    let unit = fenced(stores, at(3, 0), number).await;
    let marked = store.mark_due(unit, &[card(1)], at(3, 0), seq(1)).await;
    let unit = sure(marked, "mark_due");
    let made = store.make_due(unit, &[card(2)], at(20, 0)).await;
    stores.finish(sure(made, "make_due")).await;
    let unit = fenced(stores, at(4, 0), number).await;
    let failing = store.keep_failing(unit, card(2), at(4, 0), at(40, 0)).await;
    drop(sure(failing, "keep_failing"));
    let first_after = since(stores, &acme, number, card(1)).await;
    let second_after = since(stores, &acme, number, card(2)).await;
    let (_, due_after) = kept(stores, at(4, 0), number, &cards).await;

    assert_eq!(before, None);
    assert_eq!((first, second), (Some(at(2, 1)), Some(at(2, 0))));
    assert_eq!(theirs, None);
    assert_eq!(due, [Some(at(12, 0)), Some(at(30, 0))]);
    assert_eq!((first_after, second_after), (first, second));
    assert_eq!(due_after, [Some(at(3, 0)), Some(at(20, 0))]);
}

/// A due time kept for a card clears since when it has failed, whether the card is then due at a time or at none, and leaves every other card's.
///
/// Scenario: a lease is claimed at 0 s. A unit at 1 s keeps the cards 1, 2 and 3 as failing since 1 s and due at 11 s; a unit at 2 s keeps the card 1 due at no time and the card 2 due at 60 s.
///
/// Expected behavior:
/// - the cards 1 and 2 have failed since no time, and are due as kept, at no time and at 60 s;
/// - the card 3 has still failed since 1 s, and is due at 11 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_due_time_kept_clears_since_when_the_card_failed<S: Stores>(stores: &S) {
    let store = stores.store();
    let acme = organisation(ORGANISATION);
    let cards = [card(1), card(2), card(3)];
    let number = engine(stores, at(0, 0)).await;
    let mut unit = fenced(stores, at(1, 0), number).await;
    for each in cards {
        let failing = store.keep_failing(unit, each, at(1, 0), at(11, 0)).await;
        unit = sure(failing, "keep_failing");
    }
    stores.finish(unit).await;
    let unit = fenced(stores, at(2, 0), number).await;
    let unit = sure(store.keep_due(unit, card(1), None).await, "keep_due");
    let unit = sure(
        store.keep_due(unit, card(2), Some(at(60, 0))).await,
        "keep_due",
    );
    stores.finish(unit).await;

    let mut failing = Vec::new();
    for each in cards {
        failing.push(since(stores, &acme, number, each).await);
    }
    let (_, due) = kept(stores, at(3, 0), number, &cards).await;

    assert_eq!(failing, [None, None, Some(at(1, 0))]);
    assert_eq!(due, [None, Some(at(60, 0)), Some(at(11, 0))]);
}

/// Returns since when `card` of the organisation `id` has failed, as a unit of that organisation fenced for the lease numbered `number` reads it; the unit writes nothing.
async fn since<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    number: LeaseNumber,
    card: CardId,
) -> Option<Time> {
    let unit = fenced_in(stores, id, at(5, 0), number).await;
    let read = stores.store_of(id).failing_since(unit, card).await;
    sure(read, "failing_since").1
}
