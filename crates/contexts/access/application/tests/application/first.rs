// SPDX-License-Identifier: Apache-2.0
//! The first token: kept for the first of the addresses given, only where none of them holds a live one, or beside a live one where that is asked for.

use std::slice;
use std::str::FromStr;

use access_infrastructure::testing::Empty;
use access_ports::suite::Stores;
use access_ports::{Failure, Found};
use firstorder_access_application::{Email, First, Store, TokenType, When, first_token, owners};
use wire::Sample;
use wire::access::Role;
use wire::policy::{self, People, Person};

use crate::given::{actor, address, elsewhere, ours, token};

/// Returns the sample people, whose owner is `grace@example.com`, with a second owner, `Hopper@Example.com`, listed last.
fn people() -> People {
    let mut people = People::samples().remove(0);
    people.person.push(Person {
        email: policy::Email::from_str("Hopper@Example.com").unwrap(),
        name: "Hopper".to_owned(),
        role: Role::Owner,
        github: None,
        slack: None,
        linear: None,
    });
    people
}

/// Keeps the first token `n` for the owners of `people`, where none holds a live one, with the id `id` in a unit of its own, and returns what it did.
async fn kept(empty: &Empty, people: &People, id: u8, n: u8) -> First {
    kept_when(empty, &owners(people), When::NoneIsLive, id, n).await
}

/// Keeps the first token `n` for the first of `addresses`, `when` as it says, with the id `id` in a unit of its own, and returns what it did.
async fn kept_when(empty: &Empty, addresses: &[Email], when: When, id: u8, n: u8) -> First {
    let store = empty.store_of(&ours());
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (unit, first) = first_token(&store, unit, addresses, when, actor(id), &token(n))
        .await
        .unwrap();
    empty.finish(unit).await;
    first
}

/// The first token is kept for the first owner that `people.toml` lists, once: a second start finds it live, and keeps none.
///
/// Scenario: with two owners, Grace then Hopper, the first token 1 is kept with the id 1; then the token 2 with the id 2; both tokens are read by their hashes.
///
/// Expected behavior:
/// - the first is kept, for Grace, whose address is the actor 1, and the second is not, since Grace holds a live token;
/// - the token 1 is live, Grace's, of the type `laptop`, and the token 2 is not kept.
#[tokio::test]
async fn the_first_token_is_kept_for_the_first_owner_once() {
    let empty = Empty::create().await.unwrap();
    let people = people();

    let first = kept(&empty, &people, 1, 1).await;
    let second = kept(&empty, &people, 2, 2).await;
    let one = empty
        .store_of(&ours())
        .token(&token(1).hash())
        .await
        .unwrap();
    let two = empty
        .store_of(&ours())
        .token(&token(2).hash())
        .await
        .unwrap();
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (_, grace) = empty
        .store_of(&ours())
        .actor(unit, &address("grace@example.com"), actor(5))
        .await
        .unwrap();
    empty.remove().await.unwrap();

    assert_eq!(first, First::Kept(actor(1)));
    assert_eq!(grace, actor(1));
    assert_eq!(second, First::Held);
    assert_eq!(
        one,
        Found::Live {
            actor: actor(1),
            r#type: TokenType::Laptop
        }
    );
    assert_eq!(two, Found::NotKept);
}

/// No first token is kept where any owner holds a live token, the first owner or another.
///
/// Scenario: with two owners, Grace then Hopper, Hopper's token 9 is kept by hand, as a sign-in would keep it; then the first token 1 is kept.
///
/// Expected behavior:
/// - none is kept, since Hopper holds a live token, and the token 1 is not kept.
#[tokio::test]
async fn no_first_token_is_kept_where_another_owner_holds_a_live_one() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store_of(&ours());
    let hopper = address("hopper@example.com");
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (unit, _) = store.live(unit, slice::from_ref(&hopper)).await.unwrap();
    let (unit, holder) = store.actor(unit, &hopper, actor(9)).await.unwrap();
    let unit = store
        .keep_token(unit, &token(9).hash(), holder, TokenType::Laptop)
        .await
        .unwrap();
    empty.finish(unit).await;

    let first = kept(&empty, &people(), 1, 1).await;
    let one = store.token(&token(1).hash()).await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(first, First::Held);
    assert_eq!(one, Found::NotKept);
}

/// Another token is kept beside a live one where it is asked for always, for the first of the addresses, and the earlier one stays live.
///
/// Scenario: for Hopper and then Grace, the first token 1 is kept with the id 1 where none is live, and then the token 2 always, with the id 2; both tokens are read by their hashes.
///
/// Expected behavior:
/// - both are kept for Hopper, the actor 1, though Grace is among the addresses;
/// - both are live, Hopper's, of the type `laptop`.
#[tokio::test]
async fn another_token_is_kept_beside_a_live_one_where_it_is_always_asked_for() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store_of(&ours());
    let addresses = [address("hopper@example.com"), address("grace@example.com")];

    let first = kept_when(&empty, &addresses, When::NoneIsLive, 1, 1).await;
    let second = kept_when(&empty, &addresses, When::Always, 2, 2).await;
    let one = store.token(&token(1).hash()).await.unwrap();
    let two = store.token(&token(2).hash()).await.unwrap();
    let hopper = store.actors(&addresses).await.unwrap();
    empty.remove().await.unwrap();

    let live = Found::Live {
        actor: actor(1),
        r#type: TokenType::Laptop,
    };
    assert_eq!([first, second], [First::Kept(actor(1)); 2]);
    assert_eq!([one, two], [live; 2]);
    assert_eq!(hopper, [(address("hopper@example.com"), actor(1))].into());
}

/// A first token whose text names another organisation than the store's is misused, and keeps nothing: a token is kept in the organisation that its text names, where alone it is looked up.
///
/// Scenario: with the sample people, whose owner is Grace, the token 1 of `beta` is kept as the first token in a unit of the store of `test`; then that token is read by its hash, and Grace's actor is asked for with the id 5 in a later unit.
///
/// Expected behavior:
/// - the keeping is `Misused`;
/// - the token is not kept, and Grace's actor is the actor 5, which no earlier unit kept.
#[tokio::test]
async fn a_first_token_of_another_organisation_is_misused_and_keeps_nothing() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store_of(&ours());
    let owners = owners(&People::samples().remove(0));
    let unit = empty.begin_now(&ours()).await.unwrap();

    let refused = first_token(
        &store,
        unit,
        &owners,
        When::NoneIsLive,
        actor(1),
        &elsewhere(1),
    )
    .await
    .err();
    let found = store.token(&elsewhere(1).hash()).await.unwrap();
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (_, grace) = store
        .actor(unit, &address("grace@example.com"), actor(5))
        .await
        .unwrap();
    empty.remove().await.unwrap();

    assert!(matches!(refused, Some(Failure::Misused(_))), "{refused:?}");
    assert_eq!(found, Found::NotKept);
    assert_eq!(grace, actor(5));
}

/// A policy that names no owner keeps no first token.
///
/// Scenario: the sample people without their owner; the first token 1 is kept.
///
/// Expected behavior:
/// - it is not kept, since there is no owner, and the token 1 is not kept.
#[tokio::test]
async fn a_policy_that_names_no_owner_keeps_no_first_token() {
    let empty = Empty::create().await.unwrap();
    let mut people = People::samples().remove(0);
    people.person.retain(|person| person.role != Role::Owner);

    let first = kept(&empty, &people, 1, 1).await;
    let one = empty
        .store_of(&ours())
        .token(&token(1).hash())
        .await
        .unwrap();
    empty.remove().await.unwrap();

    assert_eq!(first, First::NoOwner);
    assert_eq!(one, Found::NotKept);
}
