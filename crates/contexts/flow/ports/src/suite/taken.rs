// SPDX-License-Identifier: Apache-2.0
//! The clause of what the engine has taken: how far it has taken each organisation's arrivals.

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, card, case, engine, fenced_in, kept_in, organisation, seq, sure, taken,
};
use crate::{Cell, Place, Store};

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
