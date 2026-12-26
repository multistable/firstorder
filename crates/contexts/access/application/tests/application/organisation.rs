// SPDX-License-Identifier: Apache-2.0
//! An organisation's making: its row, the platform's actor and its first member, in one unit, once; and never again where it was removed.

use std::slice;
use std::str::FromStr;

use access_infrastructure::testing::{DatabaseRole, Empty};
use access_ports::suite::Stores;
use firstorder_access_application::{Made, NewOrganisation, Store, make_organisation};
use wire::board::ActorId;
use wire::policy;

use crate::given::{actor, address, ours};

/// Returns an organisation with the person at `first` named first in it, which the store of the tests' organisation makes.
fn new(first: &str) -> NewOrganisation {
    NewOrganisation::new(&policy::Email::from_str(first).unwrap())
}

/// Returns the platform's actor and Grace's, as the store keeps them, each asked with an id that it keeps already or with one that no test gives, in a unit that is dropped.
async fn kept(empty: &Empty) -> (ActorId, ActorId) {
    let store = empty.store_of(&ours());
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (unit, platform) = store.platform(unit, actor(90)).await.unwrap();
    let (_, grace) = store
        .actor(unit, &address("grace@example.com"), actor(91))
        .await
        .unwrap();
    (platform, grace)
}

/// An organisation is made once, with the platform's actor and the person named first in it, and a later making of its id writes nothing.
///
/// Scenario: on an empty database, `test` is made with Grace named first, the platform's id 1 and Grace's 2; it is then made again, with the ids 3 and 4.
///
/// Expected behavior:
/// - the first making is new, with the platform's actor 1 and Grace's 2;
/// - the second finds it kept;
/// - the store keeps the platform as the actor 1 and Grace as the actor 2, and Grace as the one member of `test`.
#[tokio::test]
async fn an_organisation_is_made_once_with_the_platform_and_its_first_member() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    let store = empty.store_of(&ours());
    let organisation = new("Grace@Example.com");

    let first = make_organisation(
        &store,
        empty.unbound().await,
        &organisation,
        actor(1),
        actor(2),
    )
    .await
    .unwrap();
    let again = make_organisation(
        &store,
        empty.unbound().await,
        &organisation,
        actor(3),
        actor(4),
    )
    .await
    .unwrap();
    let actors = kept(&empty).await;
    let members = empty.members().await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(members, [(ours().to_string(), actor(2))]);

    assert_eq!(
        first,
        Made::New {
            platform: actor(1),
            first: actor(2)
        }
    );
    assert_eq!(again, Made::Kept);
    assert_eq!(actors, (actor(1), actor(2)));
}

/// An organisation whose first rows fail keeps none of them: its row, the platform's actor and its member are kept together, or not at all.
///
/// Scenario: on an empty database, Ada's actor is kept as the id 2; `test` is made with Grace named first, the platform's id 1 and Grace's 2, which Ada holds; it is then made with the ids 5 and 6.
///
/// Expected behavior:
/// - the first making fails as `Corrupt`;
/// - the second is new, with the platform's actor 5 and Grace's 6, since the first kept neither the organisation nor the platform's actor;
/// - the store keeps Grace's actor 6 as the one member.
#[tokio::test]
async fn an_organisation_whose_first_rows_fail_keeps_none_of_them() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    let store = empty.store_of(&ours());
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (unit, _) = store
        .actor(unit, &address("ada@example.com"), actor(2))
        .await
        .unwrap();
    empty.finish(unit).await;
    let organisation = new("grace@example.com");

    let failed = make_organisation(
        &store,
        empty.unbound().await,
        &organisation,
        actor(1),
        actor(2),
    )
    .await;
    let made = make_organisation(
        &store,
        empty.unbound().await,
        &organisation,
        actor(5),
        actor(6),
    )
    .await
    .unwrap();
    let members = empty.members().await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(members, [(ours().to_string(), actor(6))]);

    assert!(
        matches!(
            failed,
            Err(firstorder_access_application::Failure::Corrupt(_))
        ),
        "{failed:?}"
    );
    assert_eq!(
        made,
        Made::New {
            platform: actor(5),
            first: actor(6)
        }
    );
}

/// An organisation that was removed is refused, and its making writes nothing: its id is never given again.
///
/// Scenario: on an empty database, `test` is made with Grace named first, and is then marked removed; it is made again with Hopper named first.
///
/// Expected behavior:
/// - the second making is refused as removed;
/// - the store keeps no actor of Hopper's address.
#[tokio::test]
async fn a_removed_organisation_is_refused_and_its_making_writes_nothing() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    let store = empty.store_of(&ours());
    make_organisation(
        &store,
        empty.unbound().await,
        &new("grace@example.com"),
        actor(1),
        actor(2),
    )
    .await
    .unwrap();
    let marked = empty.mark_removed(&ours()).await.unwrap();

    let again = make_organisation(
        &store,
        empty.unbound().await,
        &new("hopper@example.com"),
        actor(3),
        actor(4),
    )
    .await
    .unwrap();
    let hopper = store
        .actors(slice::from_ref(&address("hopper@example.com")))
        .await
        .unwrap();
    empty.remove().await.unwrap();

    assert!(marked);
    assert_eq!(again, Made::Removed);
    assert!(hopper.is_empty(), "{hopper:?}");
}
