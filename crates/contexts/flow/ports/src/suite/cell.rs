// SPDX-License-Identifier: Apache-2.0
//! The clause of the cell's side's reads: bound to no organisation, it reads every organisation's place and which organisations hold cards due, of what units kept alone.

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, card, engine, fenced_in, organisation, seq, sure,
};
use crate::{Cell, Store};

/// The cell's side reads the engine's place in every organisation where it has followed a line, and each organisation that holds a card due by a time, once and by id, of what units kept alone.
///
/// Scenario: the cell's side reads the places, and claims a lease at 0 s. A unit of `acme` at 1 s makes its card 1 due at 5 s through the line 3; one of `beta` at 2 s makes its card 1 due at 20 s through the line 1, and keeps its card 2 due at no time; one of `gamma` at 3 s keeps its cards 1 and 2 due at 8 s, and moves no place. A unit of `acme` at 4 s then makes its card 2 due at 1 s through the line 9, and is not kept while the cell's side reads the places, and which organisations hold cards due by 4 s, by 5 s, by 10 s and by 20 s.
///
/// Expected behavior:
/// - before any unit, no organisation has a place;
/// - the places are `acme`'s at the line 3 and `beta`'s at the line 1, and `gamma` has none: the unit that is not kept moved none;
/// - by 4 s no organisation holds a card due, the unit not kept having made none due; by 5 s `acme`; by 10 s `acme` and `gamma`, each once; by 20 s `acme`, `beta` and `gamma`.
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
    let unit = fenced_in(stores, &acme, at(1, 0), number).await;
    let unit = sure(
        stores
            .store_of(&acme)
            .mark_due(unit, &[card(1)], at(5, 0), seq(3))
            .await,
        "mark_due",
    );
    stores.finish(unit).await;
    let theirs = stores.store_of(&beta);
    let unit = fenced_in(stores, &beta, at(2, 0), number).await;
    let unit = sure(
        theirs.mark_due(unit, &[card(1)], at(20, 0), seq(1)).await,
        "mark_due",
    );
    let unit = sure(theirs.keep_due(unit, card(2), None).await, "keep_due");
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
        due.push(sure(cell.organisations_due(at(seconds, 0)).await, "due"));
    }
    drop(open);

    assert_eq!(before, []);
    assert_eq!(places, [(acme.clone(), seq(3)), (beta.clone(), seq(1))]);
    assert_eq!(
        due,
        [
            vec![],
            vec![acme.clone()],
            vec![acme.clone(), gamma.clone()],
            vec![acme, beta, gamma],
        ]
    );
}
