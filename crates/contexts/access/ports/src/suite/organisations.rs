// SPDX-License-Identifier: Apache-2.0
//! The clauses of the organisations: each made once, in a unit of the store's own that it binds, and never again where it was removed; and their members, kept in a unit bound to their organisation.

use wire::access::OrganisationId;

use crate::suite::Stores;
use crate::suite::given::{actor, at, case, email, sure};
use crate::{Organisation, Store};

/// Returns the organisation's id `text`.
fn id(text: &str) -> OrganisationId {
    sure(text.parse(), "an organisation's id")
}

/// Makes the organisation `acme` in a unit of the store's own, with Grace, the actor 1, as its member, and keeps the unit; returns what the store kept of it.
async fn made<S: Stores>(stores: &S) -> Organisation {
    let store = stores.store();
    let unit = sure(store.begin().await, "begin");
    let (unit, kept) = sure(store.organisation(unit, &id("acme")).await, "organisation");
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
/// Scenario: a unit of the store's own makes `acme`, keeps Grace's actor and her membership, and is kept; a later unit asks to make `acme`, and then `beta`, each in a unit of its own.
///
/// Expected behavior:
/// - the first unit makes `acme`, and keeps its member, since it is bound to it;
/// - the later unit finds `acme` kept, and makes `beta`, which was not.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_organisation_is_made_once_in_a_unit_bound_to_it<S: Stores>(stores: &S) {
    let store = stores.store();

    let first = made(stores).await;
    let unit = sure(store.begin().await, "begin");
    let (_, again) = sure(store.organisation(unit, &id("acme")).await, "organisation");
    let unit = sure(store.begin().await, "begin");
    let (_, other) = sure(store.organisation(unit, &id("beta")).await, "organisation");

    assert_eq!(first, Organisation::New);
    assert_eq!(again, Organisation::Kept);
    assert_eq!(other, Organisation::New);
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
    stores.removed(&id("acme")).await;

    let unit = sure(store.begin().await, "begin");
    let (unit, again) = sure(store.organisation(unit, &id("acme")).await, "organisation");
    let member = store.member(unit, actor(1)).await.err();

    assert_eq!(again, Organisation::Removed);
    assert_eq!(case(member.as_ref()), Some("Misused"));
}

/// A unit makes one organisation, and a member is kept only in a unit bound to their organisation.
///
/// Scenario: a unit of the board's store, bound to no organisation, keeps Grace's actor, then her membership; a unit of the store's own makes `acme`, then asks to make `beta`.
///
/// Expected behavior:
/// - the member is `Misused`;
/// - `acme` is made, and `beta` is `Misused`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_makes_one_organisation_and_keeps_members_in_it_alone<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(0, 0)).await;
    let (unit, grace) = sure(
        store
            .actor(unit, &email("grace@example.com"), actor(1))
            .await,
        "actor",
    );
    let member = store.member(unit, grace).await.err();

    let unit = sure(store.begin().await, "begin");
    let (unit, first) = sure(store.organisation(unit, &id("acme")).await, "organisation");
    let second = store.organisation(unit, &id("beta")).await.err();

    assert_eq!(case(member.as_ref()), Some("Misused"));
    assert_eq!(first, Organisation::New);
    assert_eq!(case(second.as_ref()), Some("Misused"));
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
    let holding = sure(store.begin().await, "begin");
    let (holding, first) = sure(
        store.organisation(holding, &id("acme")).await,
        "organisation",
    );
    let waiting = sure(other.begin().await, "begin");

    let (second, ()) = stores
        .both(other.organisation(waiting, &id("acme")), async {
            stores.waiting().await;
            sure(store.finish(holding).await, "finish");
        })
        .await;
    let (_, second) = sure(second, "organisation");

    assert_eq!(first, Organisation::New);
    assert_eq!(second, Organisation::Kept);
}
