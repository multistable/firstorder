// SPDX-License-Identifier: Apache-2.0
//! The clauses of the grants: kept and read until revoked, a revoked one kept, each kept and revoked only under the grants' lock, once, for a member, by an actor kept, as this program reads it back, and one unit after another.

use std::slice;

use serde_json::json;
use wire::Open;
use wire::access::{GrantGiven, GrantId};
use wire::board::ActorId;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, actor, at, at_board, at_the_board, case, email, given, granted, members,
    organisation, organisation_wide, sure,
};
use crate::{Failure, FoundGrant, Store};

/// Returns the grants of `member` that are not revoked, as a unit of the suite's organisation at `seconds` reads them.
async fn grants<S: Stores>(stores: &S, seconds: i64, member: ActorId) -> Vec<GrantGiven> {
    let unit = stores.begin(at(seconds, 0)).await;
    let (_, live) = sure(stores.store().grants(unit, member).await, "grants");
    live
}

/// Returns what the store keeps of the grant numbered `n`, as a unit of the suite's organisation at `seconds` reads it.
async fn grant<S: Stores>(stores: &S, seconds: i64, n: u128) -> FoundGrant {
    let unit = stores.begin(at(seconds, 0)).await;
    let (_, found) = sure(
        stores.store().grant(unit, GrantId::numbered(n)).await,
        "grant",
    );
    found
}

/// Returns a unit of the suite's organisation at `seconds` that has locked the grants.
async fn locked<S: Stores>(stores: &S, seconds: i64) -> <S::Store as Store>::Unit {
    let unit = stores.begin(at(seconds, 0)).await;
    sure(stores.store().lock_grants(unit).await, "lock_grants")
}

/// Revokes the grant numbered `n`, by the actor `by`, in a unit of the suite's organisation at `seconds`, and keeps the unit.
async fn revoked<S: Stores>(stores: &S, seconds: i64, n: u128, by: ActorId) {
    let unit = locked(stores, seconds).await;
    let unit = sure(
        stores
            .store()
            .revoke_grant(unit, GrantId::numbered(n), by)
            .await,
        "revoke_grant",
    );
    stores.finish(unit).await;
}

/// A member's grants are those kept for them and not revoked, each at its own place, in the order that they were given in, then of their ids.
///
/// Scenario: Grace and Ada are members; a unit at 0 s keeps the grant 3, `engineer` at the board `factory`, to Grace; a unit at 1 s keeps the grants 2, `admin` at the organisation, and 1, `viewer` at the board `ops`, to Grace, and 4, `engineer` at the board `factory`, to Ada; Grace's grants are read; a unit at 2 s revokes the grant 1; each one's grants are read.
///
/// Expected behavior:
/// - Grace's grants are first 3, 1 and 2, each as it was given, the grant 3 at `factory` and the grant 1 at `ops`, then 3 and 2;
/// - Ada's is the grant 4.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_grant_is_kept_and_read_until_it_is_revoked<S: Stores>(stores: &S) {
    let (grace, ada) = (actor(1), actor(2));
    members(stores, &organisation(ORGANISATION), &[grace, ada]).await;
    let first = at_board(3, grace, "engineer");
    let admin = organisation_wide(2, grace, "admin");
    let viewer = at_the_board("ops", 1, grace, "viewer");
    let theirs = at_board(4, ada, "engineer");
    given(stores, 0, slice::from_ref(&first), ada).await;
    given(
        stores,
        1,
        &[admin.clone(), viewer.clone(), theirs.clone()],
        ada,
    )
    .await;

    let before = grants(stores, 2, grace).await;
    revoked(stores, 2, 1, ada).await;
    let after = grants(stores, 3, grace).await;
    let other = grants(stores, 3, ada).await;

    assert_eq!(before, [first.clone(), viewer, admin.clone()]);
    assert_eq!(after, [first, admin]);
    assert_eq!(other, [theirs]);
}

/// The live grants are every member's that are kept and not revoked, each as it was given, in the order that they were given in, then of their ids.
///
/// Scenario: Grace and Ada are members; a unit at 0 s keeps the grant 3, `engineer` at the board `factory`, to Grace; a unit at 1 s keeps the grants 2, `admin` at the organisation, to Ada, and 1, `viewer` at the board `ops`, to Grace; the live grants are read; a unit at 2 s revokes the grant 1; they are read again.
///
/// Expected behavior:
/// - they are first 3, 1 and 2, each as it was given, then 3 and 2.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_live_grants_are_every_members_that_are_not_revoked<S: Stores>(stores: &S) {
    let store = stores.store();
    let (grace, ada) = (actor(1), actor(2));
    members(stores, &organisation(ORGANISATION), &[grace, ada]).await;
    let first = at_board(3, grace, "engineer");
    let admin = organisation_wide(2, ada, "admin");
    let viewer = at_the_board("ops", 1, grace, "viewer");
    given(stores, 0, slice::from_ref(&first), ada).await;
    given(stores, 1, &[admin.clone(), viewer.clone()], ada).await;

    let before = sure(store.live_grants().await, "live_grants");
    revoked(stores, 2, 1, ada).await;
    let after = sure(store.live_grants().await, "live_grants");

    assert_eq!(before, [first.clone(), viewer, admin.clone()]);
    assert_eq!(after, [first, admin]);
}

/// A revoked grant is kept, and read by its id as revoked, as it was given; it is revoked once, and a grant that is not kept is not revoked, before or after.
///
/// Scenario: Grace and Ada are members, and the grant 1 to Grace is kept at 0 s; the grants 1 and 2 are read; a unit at 1 s revokes the grant 1; a unit at 2 s revokes it again; another revokes the grant 2, which no unit kept; the grant 1 is read; the grant 2 is then kept to Grace at 3 s, and read.
///
/// Expected behavior:
/// - at first the grant 1 is live and the grant 2 is not kept;
/// - each of the last two revocations is `Corrupt`;
/// - the grant 1 is then revoked, as it was given, and the grant 2, kept, is live.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_revoked_grant_is_kept_and_read_as_revoked<S: Stores>(stores: &S) {
    let store = stores.store();
    let (grace, ada) = (actor(1), actor(2));
    members(stores, &organisation(ORGANISATION), &[grace, ada]).await;
    let first = at_board(1, grace, "engineer");
    let second = at_board(2, grace, "engineer");
    given(stores, 0, slice::from_ref(&first), ada).await;

    let live = grant(stores, 1, 1).await;
    let none = grant(stores, 1, 2).await;
    revoked(stores, 1, 1, ada).await;
    let again = store
        .revoke_grant(locked(stores, 2).await, GrantId::numbered(1), ada)
        .await
        .err();
    let unkept = store
        .revoke_grant(locked(stores, 2).await, GrantId::numbered(2), ada)
        .await
        .err();
    let kept = grant(stores, 3, 1).await;
    given(stores, 3, slice::from_ref(&second), ada).await;
    let later = grant(stores, 4, 2).await;

    assert_eq!(live, FoundGrant::Live(first.clone()));
    assert_eq!(none, FoundGrant::NotKept);
    assert_eq!(
        [case(again.as_ref()), case(unkept.as_ref())],
        [Some("Corrupt"); 2]
    );
    assert_eq!(kept, FoundGrant::Revoked(first));
    assert_eq!(later, FoundGrant::Live(second));
}

/// A grant kept or revoked in a unit that has not locked the grants is misused, and changes nothing; and so are the grants locked after the tokens.
///
/// Scenario: Grace is a member, and the grant 1 to her is kept at 0 s; a unit at 1 s that has locked nothing keeps the grant 2 to her; another revokes the grant 1; a third locks the tokens, then the grants; her grants are read.
///
/// Expected behavior:
/// - each of the three is `Misused`;
/// - her grants are the grant 1 alone.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_grant_kept_or_revoked_without_the_grants_lock_is_misused<S: Stores>(stores: &S) {
    let store = stores.store();
    let grace = actor(1);
    members(stores, &organisation(ORGANISATION), &[grace]).await;
    let first = at_board(1, grace, "engineer");
    given(stores, 0, slice::from_ref(&first), grace).await;

    let unit = stores.begin(at(1, 0)).await;
    let kept = store
        .keep_grant(unit, &at_board(2, grace, "engineer"), grace)
        .await
        .err();
    let unit = stores.begin(at(1, 0)).await;
    let revoked = store
        .revoke_grant(unit, GrantId::numbered(1), grace)
        .await
        .err();
    let unit = stores.begin(at(1, 0)).await;
    let owner = email("grace@example.com");
    let (unit, _) = sure(store.live(unit, slice::from_ref(&owner)).await, "live");
    let after = store.lock_grants(unit).await.err();
    let live = grants(stores, 2, grace).await;

    assert_eq!(
        [
            case(kept.as_ref()),
            case(revoked.as_ref()),
            case(after.as_ref())
        ],
        [Some("Misused"); 3]
    );
    assert_eq!(live, [first]);
}

/// A grant that the store keeps already is not kept again: it is `Corrupt`, for its member or another, and stays as it was given.
///
/// Scenario: Grace and Ada are members, and the grant 1 to Grace is kept at 0 s; a unit at 1 s keeps the same grant 1 to Grace again, and another the grant 1 to Ada; the grant 1 and Grace's grants are read.
///
/// Expected behavior:
/// - each of the two later keeps is `Corrupt`;
/// - the grant 1 is live, to Grace, and is her one grant.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_grant_kept_twice_is_corrupt<S: Stores>(stores: &S) {
    let (grace, ada) = (actor(1), actor(2));
    members(stores, &organisation(ORGANISATION), &[grace, ada]).await;
    let first = at_board(1, grace, "engineer");
    given(stores, 0, slice::from_ref(&first), ada).await;

    let same = refused(stores, &first, ada).await;
    let another = refused(stores, &at_board(1, ada, "engineer"), ada).await;
    let kept = grant(stores, 2, 1).await;
    let live = grants(stores, 2, grace).await;

    assert_eq!(
        case(same.as_ref()),
        Some("Corrupt"),
        "to the member who holds it"
    );
    assert_eq!(case(another.as_ref()), Some("Corrupt"), "to another");
    assert_eq!(kept, FoundGrant::Live(first.clone()));
    assert_eq!(live, [first]);
}

/// A grant to an actor who is no member of the organisation is `Corrupt`, and keeps nothing.
///
/// Scenario: Grace is a member; a unit keeps Ada's actor 2, who is made no member; a unit at 1 s keeps the grant 1 to Ada; the grant 1 is read.
///
/// Expected behavior:
/// - the keep is `Corrupt`;
/// - the grant 1 is not kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_grant_to_an_actor_who_is_no_member_is_corrupt<S: Stores>(stores: &S) {
    let grace = actor(1);
    members(stores, &organisation(ORGANISATION), &[grace]).await;
    let unit = stores.begin(at(0, 0)).await;
    let (unit, ada) = sure(
        stores
            .store()
            .actor(unit, &email("ada@example.com"), actor(2))
            .await,
        "actor",
    );
    stores.finish(unit).await;

    let kept = refused(stores, &at_board(1, ada, "engineer"), grace).await;
    let found = grant(stores, 2, 1).await;

    assert_eq!(case(kept.as_ref()), Some("Corrupt"));
    assert_eq!(found, FoundGrant::NotKept);
}

/// An actor who is no member of the organisation has no grants, whether or not the store keeps the actor, and asking for theirs is no failure.
///
/// Scenario: Grace is a member, and the grant 1 to her is kept at 0 s; a unit keeps Ada's actor 2, who is made no member; the grants of Ada, and of the actor 9, which no unit kept, are read.
///
/// Expected behavior:
/// - each of the two has none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_actor_who_is_no_member_has_no_grants<S: Stores>(stores: &S) {
    let grace = actor(1);
    members(stores, &organisation(ORGANISATION), &[grace]).await;
    given(stores, 0, &[at_board(1, grace, "engineer")], grace).await;
    let unit = stores.begin(at(0, 0)).await;
    let (unit, ada) = sure(
        stores
            .store()
            .actor(unit, &email("ada@example.com"), actor(2))
            .await,
        "actor",
    );
    stores.finish(unit).await;

    let no_member = grants(stores, 1, ada).await;
    let no_actor = grants(stores, 1, actor(9)).await;

    assert_eq!([no_member, no_actor], [vec![], vec![]]);
}

/// A grant given, or revoked, by an actor that no unit kept is `Corrupt`, and changes nothing.
///
/// Scenario: Grace is a member, and the grant 1 to her is kept at 0 s; units at 1 s keep the grant 2 to her, by the actor 9, which no unit kept, and revoke the grant 1 by that actor; both grants are read.
///
/// Expected behavior:
/// - each is `Corrupt`;
/// - the grant 1 is live, and the grant 2 is not kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_grant_given_or_revoked_by_an_actor_that_no_unit_kept_is_corrupt<S: Stores>(
    stores: &S,
) {
    let grace = actor(1);
    members(stores, &organisation(ORGANISATION), &[grace]).await;
    let first = at_board(1, grace, "engineer");
    given(stores, 0, slice::from_ref(&first), grace).await;

    let kept = refused(stores, &at_board(2, grace, "engineer"), actor(9)).await;
    let revoked = stores
        .store()
        .revoke_grant(locked(stores, 1).await, GrantId::numbered(1), actor(9))
        .await
        .err();
    let found = [grant(stores, 2, 1).await, grant(stores, 2, 2).await];

    assert_eq!(
        [case(kept.as_ref()), case(revoked.as_ref())],
        [Some("Corrupt"); 2]
    );
    assert_eq!(found, [FoundGrant::Live(first), FoundGrant::NotKept]);
}

/// A grant whose place, or whom it is to, this program does not know, as a newer program may write each, is `Corrupt`, and is not kept: the store keeps only what it reads back.
///
/// Scenario: Grace is a member; a unit at 1 s keeps the grant 1 to a `team`, and another the grant 2 to Grace at a `project`, neither of which this program knows; both grants are read.
///
/// Expected behavior:
/// - each keep is `Corrupt`;
/// - neither grant is kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_grant_to_whom_or_at_a_place_not_known_is_corrupt<S: Stores>(stores: &S) {
    let grace = actor(1);
    members(stores, &organisation(ORGANISATION), &[grace]).await;
    let to_a_team = GrantGiven {
        to: Open::Unknown(json!({ "team": "platform" })),
        ..at_board(1, grace, "engineer")
    };
    let at_a_project = GrantGiven {
        at: Open::Unknown(json!({ "project": "launch" })),
        ..at_board(2, grace, "engineer")
    };

    let team = refused(stores, &to_a_team, grace).await;
    let project = refused(stores, &at_a_project, grace).await;
    let found = [grant(stores, 2, 1).await, grant(stores, 2, 2).await];

    assert_eq!(
        [case(team.as_ref()), case(project.as_ref())],
        [Some("Corrupt"); 2]
    );
    assert_eq!(found, [FoundGrant::NotKept, FoundGrant::NotKept]);
}

/// Of two units that lock the grants at once, the second waits until the first ends, and reads what it kept; a unit that only reads them waits for none.
///
/// Scenario: Grace is a member; a first unit at 0 s locks the grants, and keeps the grant 1 to her; while it holds the lock, a unit that locks nothing reads the grant 1 and Grace's grants, and a second unit at 1 s locks the grants, and the first is kept once the second waits; the second then reads the grant 1.
///
/// Expected behavior:
/// - the unit that only reads answers at once that the grant 1 is not kept, and that she has none, where a wait for the lock would end `Busy`;
/// - the second unit's lock waits, which the store's tests see;
/// - it finds the grant 1 live.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_units_that_lock_the_grants_at_once_the_second_waits<S: Stores>(stores: &S) {
    let (store, other) = (stores.store(), stores.store());
    let grace = actor(1);
    members(stores, &organisation(ORGANISATION), &[grace]).await;
    let first = at_board(1, grace, "engineer");
    let holding = granted(
        &store,
        locked(stores, 0).await,
        slice::from_ref(&first),
        grace,
    )
    .await;
    let waiting = stores.begin(at(1, 0)).await;

    let read = grant(stores, 1, 1).await;
    let none = grants(stores, 1, grace).await;
    let (second, ()) = stores
        .both(other.lock_grants(waiting), async {
            stores.waiting().await;
            stores.finish(holding).await;
        })
        .await;
    let unit = sure(second, "lock_grants");
    let (_, found) = sure(other.grant(unit, GrantId::numbered(1)).await, "grant");

    assert_eq!((read, none), (FoundGrant::NotKept, vec![]));
    assert_eq!(found, FoundGrant::Live(first));
}

/// A unit that is not given the grants' lock in time is `Busy`, so that its caller may try again, and the lock is given once the unit that held it has ended.
///
/// Scenario: a first unit at 0 s locks the grants, and holds the lock; a second unit at 1 s locks them, and waits past the lock's bound; the first ends, and a third unit at 2 s locks them.
///
/// Expected behavior:
/// - the second unit's lock is `Busy`;
/// - the third's is given.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_grants_lock_not_given_in_time_is_busy<S: Stores>(stores: &S) {
    let store = stores.store();
    let holding = locked(stores, 0).await;
    let waiting = stores.begin(at(1, 0)).await;

    let second = store.lock_grants(waiting).await.err();
    stores.finish(holding).await;
    let free = stores.begin(at(2, 0)).await;
    let third = store.lock_grants(free).await.err();

    assert_eq!([second, third], [Some(Failure::Busy), None]);
}

/// Returns why the store did not keep `grant`, given by the actor `by`, in a unit of the suite's organisation at 1 s that has locked the grants, where it did not.
async fn refused<S: Stores>(stores: &S, grant: &GrantGiven, by: ActorId) -> Option<Failure> {
    stores
        .store()
        .keep_grant(locked(stores, 1).await, grant, by)
        .await
        .err()
}
