// SPDX-License-Identifier: Apache-2.0
//! The clause of the cell's side's reads: bound to no organisation, it reads every organisation's place and which organisations hold cards due, of what units kept alone, while each organisation's own store still reads its own alone.

use std::num::NonZeroU16;

use wire::access::OrganisationId;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, card, engine, fenced_in, kept_in, organisation, seq, sure,
};
use crate::{Cell, Place, Store};

/// The cell's side reads the engine's place in every organisation where it has followed a line, by id, and each organisation that holds a card due by its call's time, once and by id, of what units kept alone; beside it, each organisation's own store reads its own place and cards due alone, though the three share cards' ids.
///
/// The cell's side reads across organisations by design, so what it returns does not hang on a row rule; what it must still not return is a place at none, a move that no unit kept, or an organisation twice. Each organisation's store, beside it, must return nothing of another's, whichever database role runs it.
///
/// Scenario: the cell's side reads the places, and claims a lease at 0 s. A unit of `beta` at 1 s makes its card 1 due at 20 s through the line 1, and keeps its card 2 due at no time; one of `acme` at 2 s makes its card 1 due at 5 s through the line 3, so that `beta`'s place is kept before `acme`'s, against the order of their ids; one of `gamma` at 3 s keeps its cards 1 and 2 due at 8 s, and moves no place. Units of `beta` and of `gamma` at 4 s read their place and when their cards 1 and 2 are due. A unit of `acme` at 4 s then makes its card 2 due at 1 s through the line 9, and is not kept while the cell's side reads the places, and, at 4 s, at 5 s, at 10 s and at 20 s, which organisations hold cards due, and while each organisation's store reads its cards due by 20 s.
///
/// Expected behavior:
/// - before any unit, no organisation has a place;
/// - the places are `acme`'s at the line 3 and then `beta`'s at the line 1, by id and not as they were kept, and `gamma` has none: the unit that is not kept moved none;
/// - at 4 s no organisation holds a card due, the unit not kept having made none due; at 5 s `acme`; at 10 s `acme` and `gamma`, each once; at 20 s `acme`, `beta` and `gamma`;
/// - by 20 s, `acme`'s store reads its card 1 due, `beta`'s its card 1, and `gamma`'s its cards 1 and 2;
/// - `beta`'s place is the line 1, with its card 1 due at 20 s and its card 2 at no time; `gamma` has no place, and its two cards are due at 8 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_cells_side_reads_every_organisations_place_and_which_hold_cards_due<S: Stores>(
    stores: &S,
) {
    let (acme, beta, gamma) = (
        organisation(ORGANISATION),
        organisation(OTHER),
        organisation("gamma"),
    );
    let cell = stores.cell(at(0, 0));
    let before = sure(cell.places().await, "places");
    let number = engine(stores, at(0, 0)).await;
    let theirs = stores.store_of(&beta);
    let unit = fenced_in(stores, &beta, at(1, 0), number).await;
    let unit = sure(
        theirs.mark_due(unit, &[card(1)], at(20, 0), seq(1)).await,
        "mark_due",
    );
    let unit = sure(theirs.keep_due(unit, card(2), None).await, "keep_due");
    stores.finish(unit).await;
    let unit = fenced_in(stores, &acme, at(2, 0), number).await;
    let unit = sure(
        stores
            .store_of(&acme)
            .mark_due(unit, &[card(1)], at(5, 0), seq(3))
            .await,
        "mark_due",
    );
    stores.finish(unit).await;
    let third = stores.store_of(&gamma);
    let unit = fenced_in(stores, &gamma, at(3, 0), number).await;
    let unit = sure(
        third.keep_due(unit, card(1), Some(at(8, 0))).await,
        "keep_due",
    );
    let unit = sure(
        third.keep_due(unit, card(2), Some(at(8, 0))).await,
        "keep_due",
    );
    stores.finish(unit).await;
    let cards = [card(1), card(2)];
    let in_beta = kept_in(stores, &beta, at(4, 0), number, &cards).await;
    let in_gamma = kept_in(stores, &gamma, at(4, 0), number, &cards).await;
    let unit = fenced_in(stores, &acme, at(4, 0), number).await;
    let open = sure(
        stores
            .store_of(&acme)
            .mark_due(unit, &[card(2)], at(1, 0), seq(9))
            .await,
        "mark_due",
    );

    let places = sure(cell.places().await, "places");
    let mut due = Vec::new();
    for seconds in [4, 5, 10, 20] {
        let then = stores.cell(at(seconds, 0));
        due.push(sure(then.organisations_due(None).await, "due"));
    }
    let ten = sure(NonZeroU16::new(10).ok_or("zero"), "a limit");
    let mut each_own = Vec::new();
    for id in [&acme, &beta, &gamma] {
        each_own.push(sure(stores.store_of(id).due(at(20, 0), ten).await, "due"));
    }
    drop(open);

    assert_eq!(before, []);
    assert_eq!(places, [stands(&acme, 3), stands(&beta, 1)]);
    assert_eq!(
        due,
        [
            vec![],
            vec![acme.clone()],
            vec![acme.clone(), gamma.clone()],
            vec![acme, beta, gamma],
        ]
    );
    assert_eq!(
        each_own,
        [vec![card(1)], vec![card(1)], vec![card(1), card(2)]]
    );
    assert_eq!(in_beta, (Some(seq(1)), vec![Some(at(20, 0)), None]));
    assert_eq!(in_gamma, (None, vec![Some(at(8, 0)), Some(at(8, 0))]));
}

/// Returns the place of an organisation, `id`, whose log is followed to the line `n`, and of whose inbox nothing is taken.
fn stands(id: &OrganisationId, n: u64) -> (OrganisationId, Place) {
    let place = Place {
        followed: Some(seq(n)),
        taken: None,
    };
    (id.clone(), place)
}
