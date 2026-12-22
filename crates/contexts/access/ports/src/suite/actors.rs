// SPDX-License-Identifier: Apache-2.0
//! The clauses of the actors: an address is one actor, and keeps the first id that was given for it; and the actors of the addresses asked are those that a unit kept.

use std::collections::BTreeMap;

use crate::Store;
use crate::suite::Stores;
use crate::suite::given::{actor, at, case, email, sure};

/// An address keeps the first id given for it, in its unit and in every later one, and an id that another address holds is not given again.
///
/// Scenario: a unit asks for the actor of `Grace@Example.com` with the id 1, then of `grace@example.com` with the id 2, then of `ada@example.com` with the id 2, and is kept; a later unit asks for `grace@example.com` with the id 3; another asks for `alan@example.com` with the id 1.
///
/// Expected behavior:
/// - Grace is the actor 1 each time, and Ada the actor 2;
/// - the id 1 for Alan is `Corrupt`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_address_keeps_the_first_id_given_for_it<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(0, 0)).await;
    let (unit, first) = sure(
        store
            .actor(unit, &email("Grace@Example.com"), actor(1))
            .await,
        "actor",
    );
    let (unit, again) = sure(
        store
            .actor(unit, &email("grace@example.com"), actor(2))
            .await,
        "actor",
    );
    let (unit, ada) = sure(
        store.actor(unit, &email("ada@example.com"), actor(2)).await,
        "actor",
    );
    stores.finish(unit).await;
    let unit = stores.begin(at(1, 0)).await;
    let (_, later) = sure(
        store
            .actor(unit, &email("grace@example.com"), actor(3))
            .await,
        "actor",
    );
    let unit = stores.begin(at(2, 0)).await;
    let taken = store
        .actor(unit, &email("alan@example.com"), actor(1))
        .await
        .err();

    assert_eq!([first, again, later], [actor(1); 3]);
    assert_eq!(ada, actor(2));
    assert_eq!(case(taken.as_ref()), Some("Corrupt"));
}

/// The actors of the addresses asked are those that a unit kept, each by its address, and an address that has none is left out.
///
/// Scenario: before any unit, the actors of `grace@example.com` are asked; a unit keeps the actor 1 for `grace@example.com` and the actor 2 for `ada@example.com`, and is kept; another keeps the actor 3 for `alan@example.com` and is dropped; then the actors of `grace@example.com`, `alan@example.com` and `hopper@example.com` are asked.
///
/// Expected behavior:
/// - before any unit, none is answered;
/// - after, Grace's alone, the actor 1: Ada's was not asked, Alan's was dropped, and Hopper has none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_actors_asked_are_those_that_a_unit_kept<S: Stores>(stores: &S) {
    let store = stores.store();
    let asked = [
        email("grace@example.com"),
        email("alan@example.com"),
        email("hopper@example.com"),
    ];
    let before = sure(store.actors(&asked[..1]).await, "actors");
    let unit = stores.begin(at(0, 0)).await;
    let (unit, _) = sure(
        store
            .actor(unit, &email("grace@example.com"), actor(1))
            .await,
        "actor",
    );
    let (unit, _) = sure(
        store.actor(unit, &email("ada@example.com"), actor(2)).await,
        "actor",
    );
    stores.finish(unit).await;
    let unit = stores.begin(at(1, 0)).await;
    let (unit, _) = sure(
        store
            .actor(unit, &email("alan@example.com"), actor(3))
            .await,
        "actor",
    );
    drop(unit);
    let after = sure(store.actors(&asked).await, "actors");

    assert_eq!(before, BTreeMap::new());
    assert_eq!(
        after,
        BTreeMap::from([(email("grace@example.com"), actor(1))])
    );
}
