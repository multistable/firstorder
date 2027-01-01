// SPDX-License-Identifier: Apache-2.0
//! The clauses of the actors that are the program's own: the platform's, and one of the agents of each kind (of session), each of which keeps the first id given for it, is named by no address and holds no token.

use access_domain::Bearer;
use wire::access::Kind;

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

/// The agents of each kind (of session) have an actor of their own, which keeps the first id given for it, and which is neither the platform's nor any address's.
///
/// Scenario: a unit asks for the platform's actor with the id 1, for the builds' with the id 2 and for the investigations' with the id 3, and is kept; a later unit asks for the builds' with the id 4, for the investigations' with the id 5, and for the actor of `grace@example.com` with the id 6.
///
/// Expected behavior:
/// - the builds' is the actor 2 each time, and the investigations' the actor 3;
/// - the platform is the actor 1, and Grace the actor 6.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn each_kind_of_agent_keeps_the_first_id_given_for_it<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(0, 0)).await;
    let (unit, platform) = sure(store.platform(unit, actor(1)).await, "platform");
    let (unit, build) = sure(store.agent(unit, Kind::Build, actor(2)).await, "agent");
    let (unit, investigate) = sure(
        store.agent(unit, Kind::Investigate, actor(3)).await,
        "agent",
    );
    stores.finish(unit).await;
    let unit = stores.begin(at(1, 0)).await;
    let (unit, build_again) = sure(store.agent(unit, Kind::Build, actor(4)).await, "agent");
    let (unit, investigate_again) = sure(
        store.agent(unit, Kind::Investigate, actor(5)).await,
        "agent",
    );
    let (_, grace) = sure(
        store
            .actor(unit, &email("grace@example.com"), actor(6))
            .await,
        "actor",
    );

    assert_eq!([build, build_again], [actor(2); 2]);
    assert_eq!([investigate, investigate_again], [actor(3); 2]);
    assert_eq!((platform, grace), (actor(1), actor(6)));
}

/// A token kept for an actor of the program's own, the platform's or an agent's, is `Corrupt`, and keeps nothing: neither holds a token.
///
/// Scenario: a unit asks for the platform's actor with the id 1 and for the builds' with the id 2, and is kept; for each, a later unit locks the tokens, and keeps the laptop's token of its number for it; the token is then read.
///
/// Expected behavior:
/// - each keeping is `Corrupt`;
/// - neither token is kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_kept_for_an_actor_of_the_programs_own_is_corrupt<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(0, 0)).await;
    let (unit, platform) = sure(store.platform(unit, actor(1)).await, "platform");
    let (unit, build) = sure(store.agent(unit, Kind::Build, actor(2)).await, "agent");
    stores.finish(unit).await;

    for (n, owned) in [(1, platform), (2, build)] {
        let unit = stores.begin(at(1, 0)).await;
        let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
        let kept = store
            .keep_token(unit, &token(n).hash(), &Bearer::Laptop(owned))
            .await
            .err();
        let found = sure(store.token(&token(n).hash()).await, "token");

        assert_eq!(case(kept.as_ref()), Some("Corrupt"), "{n}");
        assert_eq!(found, Found::NotKept, "{n}");
    }
}
