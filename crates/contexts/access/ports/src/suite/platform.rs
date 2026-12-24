// SPDX-License-Identifier: Apache-2.0
//! The clauses of the platform's actor: the one that the store keeps, which keeps the first id given for it, which no address names, and which holds no token.

use std::slice;

use access_domain::TokenKind;

use crate::suite::Stores;
use crate::suite::given::{actor, at, case, email, sure, token};
use crate::{Found, Store};

/// The platform's actor keeps the first id given for it, in its unit and in every later one, and the actor of an address is never the platform.
///
/// Scenario: a unit asks for the platform's actor with the id 1, then with the id 2, and is kept; a later unit asks for it with the id 3, then for the actor of `grace@example.com` with the id 4.
///
/// Expected behavior:
/// - the platform is the actor 1 each time;
/// - Grace is the actor 4, not the platform.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_platform_keeps_the_first_id_given_for_it<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(0, 0)).await;
    let (unit, first) = sure(store.platform(unit, actor(1)).await, "platform");
    let (unit, again) = sure(store.platform(unit, actor(2)).await, "platform");
    stores.finish(unit).await;
    let unit = stores.begin(at(1, 0)).await;
    let (unit, later) = sure(store.platform(unit, actor(3)).await, "platform");
    let (_, grace) = sure(
        store
            .actor(unit, &email("grace@example.com"), actor(4))
            .await,
        "actor",
    );

    assert_eq!([first, again, later], [actor(1); 3]);
    assert_eq!(grace, actor(4));
}

/// A token kept for the platform's actor is `Corrupt`, and keeps nothing: the platform holds no token.
///
/// Scenario: a unit asks for the platform's actor with the id 1, and is kept; a later unit locks the tokens, and keeps the laptop's token 1 for the actor 1; the token is then read.
///
/// Expected behavior:
/// - the keeping is `Corrupt`;
/// - the token is not kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_kept_for_the_platforms_actor_is_corrupt<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(0, 0)).await;
    let (unit, platform) = sure(store.platform(unit, actor(1)).await, "platform");
    stores.finish(unit).await;
    let grace = email("grace@example.com");

    let unit = stores.begin(at(1, 0)).await;
    let (unit, _) = sure(store.live(unit, slice::from_ref(&grace)).await, "live");
    let kept = store
        .keep_token(unit, &token(1).hash(), platform, TokenKind::Laptop)
        .await
        .err();
    let found = sure(store.token(&token(1).hash()).await, "token");

    assert_eq!(case(kept.as_ref()), Some("Corrupt"));
    assert_eq!(found, Found::NotKept);
}
