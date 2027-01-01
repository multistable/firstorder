// SPDX-License-Identifier: Apache-2.0
//! An organisation's making: its row, the platform's actor, its agents' and its first member, in one unit, once; and never again where it was removed.

use std::slice;
use std::str::FromStr;

use access_infrastructure::testing::{DatabaseRole, Empty};
use access_ports::suite::Stores;
use firstorder_access_application::{
    Failure, Founders, Made, NewOrganisation, Store, give_first_admin, make_organisation,
};
use wire::access::{At, GrantGiven, GrantId, Kind, To};
use wire::policy;

use crate::given::{actor, address, ours};

/// Returns an organisation with the person at `first` named first in it, which the store of the tests' organisation makes.
fn new(first: &str) -> NewOrganisation {
    NewOrganisation::new(&policy::Email::from_str(first).unwrap())
}

/// Returns the platform's actor numbered `platform` and the first member's numbered `first`, with the builds' numbered 100 more than the platform's, and the investigations' 100 more than the member's.
fn founders(platform: u8, first: u8) -> Founders {
    Founders {
        platform: actor(platform),
        first: actor(first),
        build: actor(100 + platform),
        investigate: actor(100 + first),
    }
}

/// Makes the tests' organisation as `new` on `empty`, with `ids`, in a unit of its own, which it finishes where the organisation was made; returns what became of it, with its actors.
async fn made(
    empty: &Empty,
    new: &NewOrganisation,
    ids: Founders,
) -> Result<Made<Founders>, Failure> {
    let store = empty.store_of(&ours());
    let unit = empty.unbound().await;
    match make_organisation(&store, unit, new, ids).await? {
        Made::New((unit, founders)) => {
            store.finish(unit).await?;
            Ok(Made::New(founders))
        }
        Made::Kept => Ok(Made::Kept),
        Made::Removed => Ok(Made::Removed),
    }
}

/// Returns the platform's actor, the two kinds of agents' and Grace's, as the store keeps them, each asked with an id that it keeps already or with one that no test gives, in a unit that is dropped.
async fn kept(empty: &Empty) -> Founders {
    let store = empty.store_of(&ours());
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (unit, platform) = store.platform(unit, actor(90)).await.unwrap();
    let (unit, build) = store.agent(unit, Kind::Build, actor(92)).await.unwrap();
    let (unit, investigate) = store
        .agent(unit, Kind::Investigate, actor(93))
        .await
        .unwrap();
    let (_, first) = store
        .actor(unit, &address("grace@example.com"), actor(91))
        .await
        .unwrap();
    Founders {
        platform,
        first,
        build,
        investigate,
    }
}

/// An organisation is made once, with the platform's actor, one of the agents of each kind (of session) and the person named first in it, and a later making of its id writes nothing.
///
/// Scenario: on an empty database, `test` is made with Grace named first, the platform's id 1, Grace's 2, the builds' 101 and the investigations' 102; it is then made again, with the ids 3, 4, 103 and 104.
///
/// Expected behavior:
/// - the first making is new, with each actor of the first ids;
/// - the second finds it kept;
/// - the store keeps each actor by its first id, and Grace as the one member of `test`.
#[tokio::test]
async fn an_organisation_is_made_once_with_the_platform_and_its_first_member() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    let organisation = new("Grace@Example.com");

    let first = made(&empty, &organisation, founders(1, 2)).await.unwrap();
    let again = made(&empty, &organisation, founders(3, 4)).await.unwrap();
    let actors = kept(&empty).await;
    let members = empty.members().await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(members, [(ours().to_string(), actor(2))]);

    assert_eq!(first, Made::New(founders(1, 2)));
    assert_eq!(again, Made::Kept);
    assert_eq!(actors, founders(1, 2));
}

/// The person named first in a new organisation holds the role `admin` at the organisation, by a grant kept with it, though nobody there could give one.
///
/// Scenario: on an empty database, `test` is made with Grace named first, the platform's id 1 and Grace's 2; in the same unit she is given the first admin's grant, of the id 7; the unit is finished, and her grants and the platform's actor's are read.
///
/// Expected behavior:
/// - the line that access owes the log is the grant 7, of the role `admin` at the organisation, to the member 2;
/// - the store keeps that grant for her, and none for the platform's actor.
#[tokio::test]
async fn the_first_member_holds_admin_by_a_grant_kept_with_the_organisation() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    let store = empty.store_of(&ours());
    let (organisation, id) = (new("grace@example.com"), GrantId::numbered(7));
    let unit = empty.unbound().await;

    let making = make_organisation(&store, unit, &organisation, founders(1, 2)).await;
    let (unit, founders) = match making.unwrap() {
        Made::New(made) => made,
        Made::Kept | Made::Removed => panic!("the organisation was there already"),
    };
    let (unit, given) = give_first_admin(&store, unit, founders, id).await.unwrap();
    store.finish(unit).await.unwrap();
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (unit, hers) = store.grants(unit, actor(2)).await.unwrap();
    let (unit, platforms) = store.grants(unit, actor(1)).await.unwrap();
    empty.finish(unit).await;
    empty.remove().await.unwrap();

    let owed = GrantGiven {
        grant: id,
        to: To::Member(actor(2)).into(),
        role: "admin".parse().unwrap(),
        at: At::Organisation.into(),
    };
    assert_eq!(given, owed);
    assert_eq!(hers, [owed]);
    assert!(platforms.is_empty(), "{platforms:?}");
}

/// An organisation whose first rows fail keeps none of them: its row, its actors and its member are kept together, or not at all.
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

    let failed = made(&empty, &organisation, founders(1, 2)).await;
    let made = made(&empty, &organisation, founders(5, 6)).await.unwrap();
    let members = empty.members().await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(members, [(ours().to_string(), actor(6))]);

    assert!(matches!(failed, Err(Failure::Corrupt(_))), "{failed:?}");
    assert_eq!(made, Made::New(founders(5, 6)));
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
    made(&empty, &new("grace@example.com"), founders(1, 2))
        .await
        .unwrap();
    let marked = empty.mark_removed(&ours()).await.unwrap();

    let again = made(&empty, &new("hopper@example.com"), founders(3, 4))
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
