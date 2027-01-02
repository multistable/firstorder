// SPDX-License-Identifier: Apache-2.0
//! The clauses of the tokens: read by their hash and the database's clock, and not kept once their organisation was removed, live by a unit's time until their type has lasted and for any owner asked, kept only under the tokens' lock, once, for an actor kept, of the kind that its type is for, or for a pool, and one unit after another; and, in `ended`, ended by their id before their time, and listed until they have ended.

mod ended;

use std::slice;

use access_domain::token::lasts;
use access_domain::{Bearer, TokenEnding, TokenType};
use wire::Time;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, actor, asked, at, case, email, far_ahead, keep_automations_token,
    keep_persons_token, kept, kept_for_pool, long_ago, organisation, pool, sure, token,
};
use crate::{Failure, Found, Store};

pub use ended::{
    a_token_found_or_ended_without_the_tokens_lock_is_misused,
    a_token_is_ended_by_its_id_and_no_other_is,
    a_token_is_neither_found_nor_ended_by_another_organisation,
    a_token_that_has_ended_is_not_ended_again,
    the_live_tokens_are_listed_and_an_actors_own_where_one_is_named,
};

/// Returns how many seconds a laptop's token lasts.
fn laptop() -> i64 {
    i64::from(lasts(TokenType::Laptop))
}

/// Returns what a store finds of a token of `type` that was made at `made`, and has run out.
fn ran_out(r#type: TokenType, made: Time) -> Found {
    Found::Ended(TokenEnding::RanOut(made.plus_seconds(lasts(r#type))))
}

/// A token is read by its hash as not kept, ended or live, by the database's clock as it reads it, whatever time the unit that kept it read.
///
/// Scenario: an owner's token 1 is kept in a unit of 1 January 2001; the token 2, in a unit of 1 January 2999, since the first has ended by then; then the tokens 1, 2 and 3 are read by their hashes, outside any unit.
///
/// Expected behavior:
/// - the token 1 has ended: it ran out, 30 days after it was made;
/// - the token 2 is live, the owner's, of the type `laptop`;
/// - the token 3 is not kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_is_read_as_not_kept_ended_or_live_by_the_databases_clock<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    let first = kept(stores, long_ago(), "grace@example.com", 1, 1).await;
    let second = kept(stores, far_ahead(), "grace@example.com", 2, 2).await;

    let ended = sure(store.token(&token(1).hash()).await, "token");
    let live = sure(store.token(&token(2).hash()).await, "token");
    let none = sure(store.token(&token(3).hash()).await, "token");

    assert!(first && second, "each token was kept");
    assert_eq!(ended, ran_out(TokenType::Laptop, long_ago()));
    assert_eq!(live, Found::Live(Bearer::Laptop(actor(1))));
    assert_eq!(none, Found::NotKept);
}

/// A pool's token is read as its pool's, by the database's clock, and is no person's.
///
/// Scenario: the pool `main`'s token 1 is kept in a unit of 1 January 2001, and its token 2 in a unit of 1 January 2999, with no actor kept; both are read by their hashes, outside any unit; and a unit of 1 January 2999 asks whether Grace holds a live token.
///
/// Expected behavior:
/// - the token 1 has ended: it ran out, 90 days after it was made;
/// - the token 2 is live, the pool `main`'s;
/// - Grace holds no live token.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_pools_token_is_its_pools_until_it_ends_and_no_persons<S: Stores>(stores: &S) {
    let store = stores.store();
    kept_for_pool(stores, long_ago(), "main", 1).await;
    kept_for_pool(stores, far_ahead(), "main", 2).await;

    let ended = sure(store.token(&token(1).hash()).await, "token");
    let live = sure(store.token(&token(2).hash()).await, "token");
    let grace = asked(stores, far_ahead(), &email("grace@example.com")).await;

    assert_eq!(ended, ran_out(TokenType::Pool, long_ago()));
    assert_eq!(live, Found::Live(Bearer::Pool(pool("main"))));
    assert!(!grace, "a pool's token is no person's");
}

/// A token is kept for an actor of the kind that its type is for, a person for a laptop's and an automation for an automation's, whose it then is; for an actor of any other kind it is `Corrupt`, and keeps nothing.
///
/// Scenario: a unit keeps Grace's actor 1 and the platform's actor 2, and the automation's actor 3 is kept by hand; then, each in a unit of 1 January 2999, the token 1 is kept as a laptop's for the automation, the token 2 as an automation's for Grace, the token 3 as an automation's for the platform, and the token 4 as an automation's for the automation; and each is read by its hash.
///
/// Expected behavior:
/// - each of the first three is `Corrupt`, and is not kept;
/// - the token 4 is live, the automation's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_is_kept_for_an_actor_of_its_own_kind<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(0, 0)).await;
    let address = email("grace@example.com");
    let (unit, grace) = sure(store.actor(unit, &address, actor(1)).await, "actor");
    let (unit, platform) = sure(store.platform(unit, actor(2)).await, "platform");
    stores.finish(unit).await;
    let automation = actor(3);
    stores
        .automation_in(&organisation(ORGANISATION), automation)
        .await;

    let mut refused = Vec::new();
    for (n, bearer) in [
        (1, Bearer::Laptop(automation)),
        (2, Bearer::Automation(grace)),
        (3, Bearer::Automation(platform)),
    ] {
        let unit = stores.begin(far_ahead()).await;
        let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
        let kept = store.keep_token(unit, &token(n).hash(), &bearer).await;
        let found = sure(store.token(&token(n).hash()).await, "token");
        refused.push((case(kept.err().as_ref()), found));
    }
    let unit = stores.begin(far_ahead()).await;
    let made = keep_automations_token(&store, unit, automation, &token(4)).await;
    stores.finish(sure(made, "keep_automations_token")).await;
    let own = sure(store.token(&token(4).hash()).await, "token");

    assert_eq!(refused, vec![(Some("Corrupt"), Found::NotKept); 3]);
    assert_eq!(own, Found::Live(Bearer::Automation(automation)));
}

/// Returns what `store` finds of the tokens 1, 2 and 3, each read by its hash.
async fn found<S: Store>(store: &S) -> [Found; 3] {
    [
        sure(store.token(&token(1).hash()).await, "token"),
        sure(store.token(&token(2).hash()).await, "token"),
        sure(store.token(&token(3).hash()).await, "token"),
    ]
}

/// A token of an organisation that was removed is not kept, whether it was live or had ended, as one that no unit kept is not; and the removal of another organisation changes nothing.
///
/// Scenario: in `acme`, an owner's token 1 is kept in a unit of 1 January 2001, and the token 2 in one of 1 January 2999; the organisations `acme` and `beta` are kept; `beta` is marked removed, and the tokens 1, 2 and 3 of `acme` are read by their hashes; then `acme` is marked removed, and the three are read again.
///
/// Expected behavior:
/// - with `beta` removed, the token 1 has ended, the token 2 is live, the owner's, and the token 3 is not kept;
/// - with `acme` removed, none of the three is kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_removed_organisations_tokens_are_not_kept<S: Stores>(stores: &S) {
    let store = stores.store();
    let (ours, other) = (organisation(ORGANISATION), organisation(OTHER));
    let first = kept(stores, long_ago(), "grace@example.com", 1, 1).await;
    let second = kept(stores, far_ahead(), "grace@example.com", 2, 2).await;
    stores.members_in(&ours, &[actor(1)]).await;
    stores.members_in(&other, &[]).await;

    stores.removed(&other).await;
    let standing = found(&store).await;
    stores.removed(&ours).await;
    let removed = found(&store).await;

    assert!(first && second, "each token was kept");
    let live = Found::Live(Bearer::Laptop(actor(1)));
    let ended = ran_out(TokenType::Laptop, long_ago());
    assert_eq!(standing, [ended, live, Found::NotKept]);
    assert_eq!(removed, [const { Found::NotKept }; 3]);
}

/// A token is live, by a unit's time, until its type has lasted from when it was made, and only for its own actor's address.
///
/// Scenario: an owner's token is kept in a unit at 0 s; units at 30 days less a microsecond, and at 30 days, ask whether the owner holds a live token; a unit at 1 s asks it of another address.
///
/// Expected behavior:
/// - the owner holds a live token a microsecond before 30 days, and none at 30 days;
/// - the other address holds none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_is_live_until_its_type_has_lasted_by_the_units_time<S: Stores>(stores: &S) {
    let grace = email("grace@example.com");
    let made = kept(stores, at(0, 0), "grace@example.com", 1, 1).await;

    let before = asked(stores, at(laptop(), -1), &grace).await;
    let then = asked(stores, at(laptop(), 0), &grace).await;
    let other = asked(stores, at(1, 0), &email("ada@example.com")).await;

    assert!(made, "the token was kept");
    assert!(before, "live a microsecond before it ends");
    assert!(!then, "ended when it ends");
    assert!(!other, "another address holds none");
}

/// A token kept in a unit that has not locked the tokens is misused, by a sentence that names the call that locks them, and keeps nothing.
///
/// Scenario: a unit keeps the owner's actor and then their token 1, and locks the tokens at no time; a later unit asks whether they hold a live one.
///
/// Expected behavior:
/// - the keep is `Misused`, and its sentence names `lock_tokens`;
/// - the owner holds no live token.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_kept_without_the_tokens_lock_is_misused<S: Stores>(stores: &S) {
    let store = stores.store();
    let grace = email("grace@example.com");
    let unit = stores.begin(at(0, 0)).await;
    let (unit, owner) = sure(store.actor(unit, &grace, actor(1)).await, "actor");
    let misused = store
        .keep_token(unit, &token(1).hash(), &Bearer::Laptop(owner))
        .await
        .err();
    let unit = stores.begin(at(1, 0)).await;
    let (_, live) = sure(store.live(unit, slice::from_ref(&grace)).await, "live");

    assert!(
        matches!(&misused, Some(Failure::Misused(said)) if said.contains("`lock_tokens`")),
        "{misused:?}"
    );
    assert!(!live, "nothing was kept");
}

/// Of two units that ask at once whether an owner holds a live token, the second waits until the first ends, and finds the token that the first kept.
///
/// Scenario: a first unit at 0 s finds that the owner holds no live token, and keeps their token 1; a second unit at 1 s asks it while the first holds the tokens' lock, and the first is kept once the second waits.
///
/// Expected behavior:
/// - the second unit's ask waits, which the store's tests see;
/// - it finds the owner's token live.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_units_that_ask_at_once_the_second_waits_and_finds_the_token_live<S: Stores>(
    stores: &S,
) {
    let (store, other) = (stores.store(), stores.store());
    let grace = email("grace@example.com");
    let unit = stores.begin(at(0, 0)).await;
    let (unit, first) = sure(store.live(unit, slice::from_ref(&grace)).await, "live");
    // By hand, under the lock that `live` took and no other, as a first token is kept.
    let (unit, owner) = sure(store.actor(unit, &grace, actor(1)).await, "actor");
    let (holding, _) = sure(
        store
            .keep_token(unit, &token(1).hash(), &Bearer::Laptop(owner))
            .await,
        "keep_token",
    );
    let waiting = stores.begin(at(1, 0)).await;

    let (second, ()) = stores
        .both(other.live(waiting, slice::from_ref(&grace)), async {
            stores.waiting().await;
            stores.finish(holding).await;
        })
        .await;
    let (_, second) = sure(second, "live");

    assert!(!first, "the first unit found none");
    assert!(second, "the second found the first's");
}

/// Of two units that lock the tokens at once, the second waits until the first ends, and then finds what it kept.
///
/// Scenario: a first unit at 0 s locks the tokens, and keeps the owner's token 1; a second unit at 1 s locks them while the first holds the lock, and the first is kept once the second waits; the second then asks whether the owner holds a live token.
///
/// Expected behavior:
/// - the second unit's lock waits, which the store's tests see;
/// - it then finds the owner's token live.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_units_that_lock_the_tokens_at_once_the_second_waits<S: Stores>(stores: &S) {
    let (store, other) = (stores.store(), stores.store());
    let grace = email("grace@example.com");
    let unit = stores.begin(at(0, 0)).await;
    let made = keep_persons_token(&store, unit, &grace, actor(1), &token(1)).await;
    let holding = sure(made, "keep_persons_token");
    let waiting = stores.begin(at(1, 0)).await;

    let (second, ()) = stores
        .both(other.lock_tokens(waiting), async {
            stores.waiting().await;
            stores.finish(holding).await;
        })
        .await;
    let unit = sure(second, "lock_tokens");
    let (_, live) = sure(other.live(unit, slice::from_ref(&grace)).await, "live");

    assert!(live, "the second found the first's");
}

/// Whether an owner holds a live token is answered for any actor whose address is among the owners asked, not the first alone.
///
/// Scenario: Ada's token 1 is kept in a unit at 0 s; a unit at 1 s asks it of Grace and Ada, in that order; another asks it of Grace alone.
///
/// Expected behavior:
/// - asked of Grace and Ada, the second holds a live token;
/// - asked of Grace alone, none is live.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_is_live_for_any_owner_asked<S: Stores>(stores: &S) {
    let store = stores.store();
    let owners = [email("grace@example.com"), email("ada@example.com")];
    let made = kept(stores, at(0, 0), "ada@example.com", 2, 1).await;

    let unit = stores.begin(at(1, 0)).await;
    let (_, both) = sure(store.live(unit, &owners).await, "live");
    let unit = stores.begin(at(1, 0)).await;
    let (_, first) = sure(store.live(unit, slice::from_ref(&owners[0])).await, "live");

    assert!(made, "the token was kept");
    assert!(both, "the second owner holds a live token");
    assert!(!first, "the first owner holds none");
}

/// A token that the store keeps already is not kept again: it is `Corrupt`, for its actor or another's.
///
/// Scenario: Grace's token 1 is kept in a unit at 0 s; a unit at 1 s locks the tokens, keeps Ada's actor, and keeps the token 1 again, for Ada.
///
/// Expected behavior:
/// - the second keep is `Corrupt`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_kept_twice_is_corrupt<S: Stores>(stores: &S) {
    let store = stores.store();
    let ada = email("ada@example.com");
    let made = kept(stores, at(0, 0), "grace@example.com", 1, 1).await;

    let unit = stores.begin(at(1, 0)).await;
    let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
    let (unit, holder) = sure(store.actor(unit, &ada, actor(2)).await, "actor");
    let again = store
        .keep_token(unit, &token(1).hash(), &Bearer::Laptop(holder))
        .await
        .err();

    assert!(made, "the token was kept");
    assert_eq!(case(again.as_ref()), Some("Corrupt"));
}

/// A token kept for an actor that no unit kept is `Corrupt`, and keeps nothing.
///
/// Scenario: a unit at 0 s locks the tokens and keeps the token 1 for the actor 9, which no unit kept; the token 1 is then read by its hash.
///
/// Expected behavior:
/// - the keep is `Corrupt`;
/// - the token 1 is not kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_kept_for_an_actor_that_no_unit_kept_is_corrupt<S: Stores>(stores: &S) {
    let store = stores.store();

    let unit = stores.begin(at(0, 0)).await;
    let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
    let unknown = store
        .keep_token(unit, &token(1).hash(), &Bearer::Laptop(actor(9)))
        .await
        .err();
    let found = sure(store.token(&token(1).hash()).await, "token");

    assert_eq!(case(unknown.as_ref()), Some("Corrupt"));
    assert_eq!(found, Found::NotKept);
}
