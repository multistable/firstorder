// SPDX-License-Identifier: Apache-2.0
//! The clauses of organisations kept apart: a store keeps and reads the actors and the tokens of its own organisation alone, in units bound to it alone, keeps a platform's actor for each, and locks each one's tokens apart.

use std::slice;

use access_domain::{Email, TokenType};
use wire::board::ActorId;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, actor, at, case, email, kept, organisation, sure, token,
};
use crate::{Found, Store};

/// A unit bound to another organisation than the store's, or to none, is misused by each call that writes or reads in a unit, and by its finishing, and keeps nothing.
///
/// Scenario: `acme`'s store is handed units bound to `beta`, one for each call: it asks for the platform's actor, for Grace's actor, to keep the actor 1 as a member, to lock the tokens, and to keep the token 1 for the actor 1, in a unit whose tokens `beta`'s store has locked; it is then handed units bound to none, one for each call: it asks for Grace's actor, for the platform's, to keep the actor 1 as a member, to lock the tokens and to keep the token 1 for the actor 1; last, it is asked to finish a unit bound to `beta` in which `beta`'s store kept Grace's actor 2, and a unit bound to none; the actors of Grace's address are then read in `acme` and in `beta`.
///
/// Expected behavior:
/// - each of the twelve calls is `Misused`;
/// - no actor of Grace's address is kept in either: the unit of `beta` that `acme`'s store was asked to finish keeps nothing.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_of_another_organisation_or_of_none_is_misused<S: Stores>(stores: &S) {
    let store = stores.store();
    let grace = email("grace@example.com");
    let beta = || stores.begin_in(organisation(OTHER), at(0, 0));
    let hash = token(1).hash();

    let platform = store.platform(beta().await, actor(1)).await.err();
    let person = store.actor(beta().await, &grace, actor(1)).await.err();
    let member = store.member(beta().await, actor(1)).await.err();
    let live = store
        .live(beta().await, slice::from_ref(&grace))
        .await
        .err();
    let (locked, _) = sure(
        stores
            .store_of(&organisation(OTHER))
            .live(beta().await, slice::from_ref(&grace))
            .await,
        "live",
    );
    let kept = store
        .keep_token(locked, &hash, actor(1), TokenType::Laptop)
        .await
        .err();
    let unbound = store
        .actor(stores.unbound().await, &grace, actor(1))
        .await
        .err();
    let unbound_platform = store.platform(stores.unbound().await, actor(1)).await.err();
    let unbound_member = store.member(stores.unbound().await, actor(1)).await.err();
    let unbound_live = store
        .live(stores.unbound().await, slice::from_ref(&grace))
        .await
        .err();
    let unbound_kept = store
        .keep_token(stores.unbound().await, &hash, actor(1), TokenType::Laptop)
        .await
        .err();
    let (written, _) = sure(
        stores
            .store_of(&organisation(OTHER))
            .actor(beta().await, &grace, actor(2))
            .await,
        "actor",
    );
    let finished = store.finish(written).await.err();
    let unbound_finished = store.finish(stores.unbound().await).await.err();
    let in_acme = sure(store.actors(slice::from_ref(&grace)).await, "actors");
    let in_beta = sure(
        stores
            .store_of(&organisation(OTHER))
            .actors(slice::from_ref(&grace))
            .await,
        "actors",
    );

    let cases = [
        &platform,
        &person,
        &member,
        &live,
        &kept,
        &unbound,
        &unbound_platform,
        &unbound_member,
        &unbound_live,
        &unbound_kept,
        &finished,
        &unbound_finished,
    ]
    .map(|failure| case(failure.as_ref()));
    assert_eq!(cases, [Some("Misused"); 12]);
    assert!(in_acme.is_empty(), "{in_acme:?}");
    assert!(in_beta.is_empty(), "{in_beta:?}");
}

/// An organisation's actors and tokens are not found under another's: its store reads its own alone, and an address is an actor of its own in each organisation.
///
/// Scenario: in `acme`, Grace's actor 1 keeps the laptop's token 1, made far ahead, so that it is live; `beta`'s store then reads the token 1, the actors of Grace's address, and whether she holds a live token, then keeps her actor with the id 2; `acme`'s store then reads the token 1 and the actors of her address.
///
/// Expected behavior:
/// - in `beta`, the token 1 is not kept, Grace has no actor and holds no live token, and her actor there is the actor 2;
/// - in `acme`, the token 1 is live, Grace's actor 1's, and her actor is the actor 1.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_organisations_actors_and_tokens_are_not_found_under_another<S: Stores>(stores: &S) {
    let grace = email("grace@example.com");
    let beta = stores.store_of(&organisation(OTHER));
    let made = kept(stores, at(0, 0), "grace@example.com", 1, 1).await;

    let found = sure(beta.token(&token(1).hash()).await, "token");
    let actors = sure(beta.actors(slice::from_ref(&grace)).await, "actors");
    let unit = stores.begin_in(organisation(OTHER), at(1, 0)).await;
    let (unit, live) = sure(beta.live(unit, slice::from_ref(&grace)).await, "live");
    let (unit, theirs) = sure(beta.actor(unit, &grace, actor(2)).await, "actor");
    stores.finish(unit).await;
    let ours = sure(stores.store().token(&token(1).hash()).await, "token");
    let in_acme = sure(
        stores.store().actors(slice::from_ref(&grace)).await,
        "actors",
    );

    assert!(made, "the token was kept in acme");
    assert_eq!(found, Found::NotKept);
    assert!(actors.is_empty(), "{actors:?}");
    assert!(!live, "no live token of Grace's in beta");
    assert_eq!(theirs, actor(2));
    assert_eq!(
        ours,
        Found::Live {
            actor: actor(1),
            r#type: TokenType::Laptop
        }
    );
    assert_eq!(in_acme.into_values().collect::<Vec<_>>(), [actor(1)]);
}

/// Each organisation keeps a platform's actor of its own, which keeps the first id given for it there.
///
/// Scenario: `acme`'s store asks for its platform's actor with the id 1, and `beta`'s with the id 2, each in a unit bound to its organisation, which is kept; later units ask `acme`'s with the id 3, and `beta`'s with the id 4.
///
/// Expected behavior:
/// - `acme`'s platform is the actor 1 each time, and `beta`'s the actor 2.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn each_organisation_keeps_a_platform_of_its_own<S: Stores>(stores: &S) {
    let (acme, beta) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let in_beta = |seconds| stores.begin_in(organisation(OTHER), at(seconds, 0));

    let first = platform(stores, &acme, stores.begin(at(0, 0)).await, 1).await;
    let other = platform(stores, &beta, in_beta(0).await, 2).await;
    let again = platform(stores, &acme, stores.begin(at(1, 0)).await, 3).await;
    let other_again = platform(stores, &beta, in_beta(1).await, 4).await;

    assert_eq!([first, again], [actor(1); 2]);
    assert_eq!([other, other_again], [actor(2); 2]);
}

/// A token is refused for an organisation's platform's actor by that organisation's own actor alone: an id that names a person in another organisation does not let it through.
///
/// Scenario: in `acme`, Grace's actor 1 keeps the laptop's token 1; in `beta`, the platform's actor is kept with the same id, 1; a later unit of `beta` locks its tokens, and keeps the laptop's token 2 for the actor 1; the token 2 is then read in `beta`, and the token 1 in `acme`.
///
/// Expected behavior:
/// - the keeping in `beta` is `Corrupt`, since the actor 1 is `beta`'s platform, and the token 2 is not kept;
/// - in `acme`, the token 1 is live, Grace's actor 1's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_is_refused_for_the_platform_of_its_own_organisation<S: Stores>(stores: &S) {
    let beta = stores.store_of(&organisation(OTHER));
    let grace = email("grace@example.com");
    let made = kept(stores, at(0, 0), "grace@example.com", 1, 1).await;
    let platform = platform(
        stores,
        &beta,
        stores.begin_in(organisation(OTHER), at(0, 0)).await,
        1,
    )
    .await;

    let unit = stores.begin_in(organisation(OTHER), at(1, 0)).await;
    let (unit, _) = sure(beta.live(unit, slice::from_ref(&grace)).await, "live");
    let refused = beta
        .keep_token(unit, &token(2).hash(), platform, TokenType::Laptop)
        .await
        .err();
    let theirs = sure(beta.token(&token(2).hash()).await, "token");
    let ours = sure(stores.store().token(&token(1).hash()).await, "token");

    assert!(made);
    assert_eq!(platform, actor(1));
    assert_eq!(case(refused.as_ref()), Some("Corrupt"));
    assert_eq!(theirs, Found::NotKept);
    assert_eq!(
        ours,
        Found::Live {
            actor: actor(1),
            r#type: TokenType::Laptop
        }
    );
}

/// A store is the one organisation's whose store it is, and no other's.
///
/// Scenario: `acme`'s store and `beta`'s are each asked whether they are `acme`'s and whether they are `beta`'s.
///
/// Expected behavior:
/// - `acme`'s is `acme`'s and not `beta`'s, and `beta`'s is `beta`'s and not `acme`'s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub fn a_store_is_its_own_organisations_alone<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let ours = stores.store();
    let theirs = stores.store_of(&beta);

    assert_eq!(
        [ours.is_of(&acme), ours.is_of(&beta)],
        [true, false],
        "acme's store"
    );
    assert_eq!(
        [theirs.is_of(&beta), theirs.is_of(&acme)],
        [true, false],
        "beta's store"
    );
}

/// One organisation's tokens' lock keeps no unit of another waiting: each organisation's tokens are locked apart.
///
/// Scenario: a unit of `acme` locks its tokens, asking whether Grace holds a live one, and holds the lock; while it holds it, a unit of `beta` asks the same of its own tokens.
///
/// Expected behavior:
/// - the unit of `beta` answers at once that she holds none, where a wait for `acme`'s lock would end `Busy` past the lock's bound.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn one_organisations_tokens_lock_keeps_no_other_waiting<S: Stores>(stores: &S) {
    let grace = email("grace@example.com");
    let unit = stores.begin(at(0, 0)).await;
    let (holding, _) = sure(
        stores.store().live(unit, slice::from_ref(&grace)).await,
        "live",
    );

    let other = asked_in_other(stores, &grace).await;
    drop(holding);

    assert_eq!(other, Ok(false));
}

/// Returns whether Grace holds a live token in `beta`, as a unit of `beta` asks it, with the case of the failure where it fails.
async fn asked_in_other<S: Stores>(
    stores: &S,
    address: &Email,
) -> Result<bool, Option<&'static str>> {
    let unit = stores.begin_in(organisation(OTHER), at(0, 0)).await;
    let store = stores.store_of(&organisation(OTHER));
    match store.live(unit, slice::from_ref(address)).await {
        Ok((_, live)) => Ok(live),
        Err(failure) => Err(case(Some(&failure))),
    }
}

/// Returns the platform's actor of `store`, asked with the id `n` in `unit`, which is then kept.
async fn platform<S: Stores>(
    stores: &S,
    store: &S::Store,
    unit: <S::Store as Store>::Unit,
    n: u8,
) -> ActorId {
    let (unit, platform) = sure(store.platform(unit, actor(n)).await, "platform");
    stores.finish(unit).await;
    platform
}
