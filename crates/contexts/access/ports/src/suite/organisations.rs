// SPDX-License-Identifier: Apache-2.0
//! The clauses of the organisations: each made once, by its own store, in a unit bound to none that the store binds, and never again where it was removed; and their members, kept in a unit bound to their organisation.

use crate::suite::Stores;
use crate::suite::given::{ORGANISATION, OTHER, actor, at, case, email, organisation, sure};
use crate::{Organisation, Store};

/// Makes the suite's organisation, `acme`, in a unit bound to none, with Grace, the actor 1, as its member, and keeps the unit; returns what the store kept of it.
async fn made<S: Stores>(stores: &S) -> Organisation {
    let store = stores.store();
    let unit = stores.unbound().await;
    let (unit, kept) = sure(
        store.organisation(unit, &organisation(ORGANISATION)).await,
        "organisation",
    );
    let (unit, grace) = sure(
        store
            .actor(unit, &email("grace@example.com"), actor(1))
            .await,
        "actor",
    );
    let unit = sure(store.member(unit, grace).await, "member");
    sure(store.finish(unit).await, "finish");
    kept
}

/// An organisation is made once: the unit that makes it is bound to it and keeps its member, and a later unit finds it kept.
///
/// Scenario: a unit bound to none makes `acme`, keeps Grace's actor and her membership, and is kept; a later unit asks `acme`'s store to make `acme`, and another asks `beta`'s store to make `beta`, each in a unit of its own, bound to none.
///
/// Expected behavior:
/// - the first unit makes `acme`, and keeps its member, since it is bound to it;
/// - the later unit finds `acme` kept, and `beta`'s store makes `beta`, which was not.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_organisation_is_made_once_in_a_unit_bound_to_it<S: Stores>(stores: &S) {
    let store = stores.store();
    let other = stores.store_of(&organisation(OTHER));

    let first = made(stores).await;
    let unit = stores.unbound().await;
    let (_, again) = sure(
        store.organisation(unit, &organisation(ORGANISATION)).await,
        "organisation",
    );
    let unit = stores.unbound().await;
    let (_, beta) = sure(
        other.organisation(unit, &organisation(OTHER)).await,
        "organisation",
    );

    assert_eq!(first, Organisation::New);
    assert_eq!(again, Organisation::Kept);
    assert_eq!(beta, Organisation::New);
}

/// An organisation that was removed is never made again: its unit writes nothing, and is bound to no organisation.
///
/// Scenario: `acme` is made, with its member, and is then marked removed, as the store's tests mark it; a later unit asks to make `acme`, then to keep Grace as a member.
///
/// Expected behavior:
/// - `acme` is removed;
/// - the member is `Misused`, since the unit is bound to no organisation.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_removed_organisation_is_never_made_again<S: Stores>(stores: &S) {
    let store = stores.store();
    made(stores).await;
    stores.removed(&organisation(ORGANISATION)).await;

    let unit = stores.unbound().await;
    let (unit, again) = sure(
        store.organisation(unit, &organisation(ORGANISATION)).await,
        "organisation",
    );
    let member = store.member(unit, actor(1)).await.err();

    assert_eq!(again, Organisation::Removed);
    assert_eq!(case(member.as_ref()), Some("Misused"));
}

/// A unit makes one organisation, a store makes its own alone, and a member is kept only in a unit bound to their organisation.
///
/// Scenario: in a unit bound to none, `acme`'s store keeps the actor 1 as a member; in another, it asks to make `beta`; in a third, it makes `acme`, then, in the same unit, which is now bound to `acme`, asks to make `acme` again, its own id, so that only the unit's binding refuses it; last, it asks to make `acme` in a unit bound to `acme` from its start.
///
/// Expected behavior:
/// - the member is `Misused`;
/// - `beta`, asked of `acme`'s store, is `Misused`;
/// - `acme` is made, and `acme` again in the unit that made it is `Misused`, and so is `acme` in a unit bound to it from its start.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_makes_one_organisation_and_keeps_members_in_it_alone<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.unbound().await;
    let member = store.member(unit, actor(1)).await.err();
    let unit = stores.unbound().await;
    let another = store.organisation(unit, &organisation(OTHER)).await.err();

    let unit = stores.unbound().await;
    let (unit, first) = sure(
        store.organisation(unit, &organisation(ORGANISATION)).await,
        "organisation",
    );
    let second = store
        .organisation(unit, &organisation(ORGANISATION))
        .await
        .err();
    let unit = stores.begin(at(0, 0)).await;
    let bound = store
        .organisation(unit, &organisation(ORGANISATION))
        .await
        .err();

    assert_eq!(case(member.as_ref()), Some("Misused"));
    assert_eq!(case(another.as_ref()), Some("Misused"));
    assert_eq!(first, Organisation::New);
    assert_eq!(case(second.as_ref()), Some("Misused"));
    assert_eq!(case(bound.as_ref()), Some("Misused"));
}

/// Of two units that make one organisation at once, the second waits until the first ends, and finds it kept.
///
/// Scenario: a first unit makes `acme` and holds it; a second unit asks to make `acme` while the first holds it, and the first is kept once the second waits.
///
/// Expected behavior:
/// - the first makes it;
/// - the second waits, which the store's tests see, and finds it kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_units_that_make_one_organisation_at_once_the_second_finds_it_kept<S: Stores>(
    stores: &S,
) {
    let (store, other) = (stores.store(), stores.store());
    let holding = stores.unbound().await;
    let (holding, first) = sure(
        store
            .organisation(holding, &organisation(ORGANISATION))
            .await,
        "organisation",
    );
    let waiting = stores.unbound().await;

    let (second, ()) = stores
        .both(
            other.organisation(waiting, &organisation(ORGANISATION)),
            async {
                stores.waiting().await;
                sure(store.finish(holding).await, "finish");
            },
        )
        .await;
    let (_, second) = sure(second, "organisation");

    assert_eq!(first, Organisation::New);
    assert_eq!(second, Organisation::Kept);
}
