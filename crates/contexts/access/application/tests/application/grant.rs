// SPDX-License-Identifier: Apache-2.0
//! A grant given and a grant revoked: who may do either and where, the row that is kept, and the line that is returned; and who holds `admin` at the organisation.

use std::slice;

use access_ports::FoundGrant;
use access_ports::suite::Stores;
use firstorder_access_application::{
    DefaultRole, Failure, Missing, NotGiven, NotRevoked, Place, Refused, Step, admins, give, revoke,
};
use wire::access::{At, Caller, GrantId, GrantRevoked, Permission, Role};

use crate::given::{actor, organisation, ours};
use crate::people::{
    ADMIN, ENGINEER, EVERY_BOARDS, MAINTAINER, NOBODY, at, board, by_hand, gave, kept, line, new,
    people, person, took,
};

/// Returns the check's refusal at `step` of `permission`, for want of `missing`, which the holders of the roles `ask` can grant.
fn refused(step: Step, permission: Permission, missing: Missing, ask: &[DefaultRole]) -> Refused {
    Refused {
        step,
        permission,
        missing,
        ask: ask.to_vec(),
    }
}

/// A grant that its giver may give is kept, and the line that the log is owed for it is returned: an administrator gives at the organisation and at any board, and a maintainer a board's roles where they maintain.
///
/// Scenario: to a member who holds none, the administrator gives `admin` at the organisation, as the grant 11, and `engineer` at the board `ops`, as 12; `factory`'s maintainer gives `maintainer` at `factory`, as 13; and the organisation's maintainer gives `member` at the organisation, as 14.
///
/// Expected behavior:
/// - each answers the payload of its own `grant.given`: its id, that member, its role and its place;
/// - the store then keeps each, live, as that payload says.
#[tokio::test]
async fn a_grant_given_is_kept_and_its_line_returned() {
    let empty = people().await;
    let mut met = Vec::new();
    for (n, giver, role, place) in [
        (11, ADMIN, "admin", Place::Organisation),
        (12, ADMIN, "engineer", board("ops")),
        (13, MAINTAINER, "maintainer", board("factory")),
        (14, EVERY_BOARDS, "member", Place::Organisation),
    ] {
        let given = gave(&empty, &person(giver), &new(n, role, place)).await;
        met.push((given.unwrap(), kept(&empty, n).await));
    }
    empty.remove().await.unwrap();

    let owed = [
        line(11, NOBODY, "admin", At::Organisation),
        line(12, NOBODY, "engineer", at("ops")),
        line(13, NOBODY, "maintainer", at("factory")),
        line(14, NOBODY, "member", At::Organisation),
    ];
    assert_eq!(met, owed.map(|line| (line.clone(), FoundGrant::Live(line))));
}

/// Whoever holds `admin` at the organisation is one of its admins, once, in the order in which each was first given it, and nobody else is: not by another role there, nor by `admin` at one board, nor by a grant that was revoked.
///
/// Scenario: beside the grants of the five, of which the administrator's is the first, these are kept by hand, one after another: `admin` at the organisation to the member who holds none, as the grant 9, and to `factory`'s engineer, as 8; `admin` at `factory` to its maintainer, as 7; and `admin` at the organisation to the administrator again, as 6. The admins are asked; then the grant 9 is revoked, and they are asked again.
///
/// Expected behavior:
/// - they are the administrator, the member who held none and the engineer, in that order;
/// - then the administrator and the engineer.
#[tokio::test]
async fn whoever_holds_admin_at_the_organisation_is_an_admin_once() {
    let empty = people().await;
    for given in [
        line(9, NOBODY, "admin", At::Organisation),
        line(8, ENGINEER, "admin", At::Organisation),
        line(7, MAINTAINER, "admin", at("factory")),
        line(6, ADMIN, "admin", At::Organisation),
    ] {
        by_hand(&empty, slice::from_ref(&given)).await;
    }
    let store = empty.store_of(&ours());

    let before = admins(&store).await;
    let revoked = took(&empty, &person(ADMIN), 9, &Place::Organisation).await;
    let after = admins(&store).await;
    empty.remove().await.unwrap();

    assert!(revoked.is_ok(), "{revoked:?}");
    assert_eq!(before, Ok([ADMIN, NOBODY, ENGINEER].map(actor).to_vec()));
    assert_eq!(after, Ok([ADMIN, ENGINEER].map(actor).to_vec()));
}

/// A grant that its giver may not give is refused by the check, and nothing is kept: a maintainer gives at no other board and not at the organisation, no role is given that holds what its giver lacks at the place, and an organisation's role is given at no board, by an administrator either.
///
/// Scenario: a member who holds none is given eight grants, 11 to 18: by `factory`'s maintainer, `engineer` at the board `ops`, and then at the organisation; by the organisation's maintainer, `admin` at the organisation; by the administrator, `admin` and then `member` at `factory`; by `factory`'s engineer, `viewer` at `factory`; by the member who holds no grant, the same; and by the administrator's laptop, the same.
///
/// Expected behavior:
/// - `ops` is refused at Organisation as an unknown resource, asking no one, and so is `factory` to the member who holds no grant;
/// - the maintainer at the organisation, and the engineer, lack `grant.give`, at Given, and are told who can grant it;
/// - the organisation's maintainer would exceed what they hold, by `card.signoff`, which an administrator can grant;
/// - each of the organisation's roles at a board is refused for its place;
/// - the laptop is refused at its ceiling;
/// - none of the eight is kept.
#[tokio::test]
async fn a_grant_that_its_giver_may_not_give_is_refused_and_not_kept() {
    let empty = people().await;
    let laptop = Caller::Laptop {
        actor: actor(ADMIN),
        role: Role::Owner,
    };
    let mut met = Vec::new();
    for (n, giver, role, place) in [
        (11, person(MAINTAINER), "engineer", board("ops")),
        (12, person(MAINTAINER), "engineer", Place::Organisation),
        (13, person(EVERY_BOARDS), "admin", Place::Organisation),
        (14, person(ADMIN), "admin", board("factory")),
        (15, person(ADMIN), "member", board("factory")),
        (16, person(ENGINEER), "viewer", board("factory")),
        (17, person(NOBODY), "viewer", board("factory")),
        (18, laptop, "viewer", board("factory")),
    ] {
        let given = gave(&empty, &giver, &new(n, role, place)).await;
        met.push((given, kept(&empty, n).await));
    }
    empty.remove().await.unwrap();

    let giving = Permission::GrantGive;
    let (admin, maintainer) = (DefaultRole::Admin, DefaultRole::Maintainer);
    let unknown = refused(Step::Organisation, giving, Missing::Resource, &[]);
    let misplaced = refused(Step::Given, giving, Missing::Place, &[]);
    let lacking = |ask| refused(Step::Given, giving, Missing::Grant, ask);
    let signoff = Permission::CardSignoff;
    assert_eq!(
        met,
        [
            unknown.clone(),
            lacking(&[admin]),
            refused(Step::Given, signoff, Missing::Exceeds, &[admin]),
            misplaced.clone(),
            misplaced,
            lacking(&[maintainer, admin]),
            unknown,
            refused(Step::Ceiling, giving, Missing::Ceiling, &[]),
        ]
        .map(|refused| (Err(NotGiven::Refused(refused)), FoundGrant::NotKept))
    );
}

/// A grant is revoked once, by whoever could give it at its place, and is kept, as revoked; the line that the log is owed for it is returned.
///
/// Scenario: `factory`'s maintainer revokes the engineer's grant 3 at `factory`, twice, and then the grant 9, which nobody gave; the administrator revokes the organisation's maintainer's grant 4.
///
/// Expected behavior:
/// - the first and the last answer the payload of their own `grant.revoked`, the grant's id;
/// - the second is told that the grant was revoked already, and the third that none is kept;
/// - the grants 3 and 4 are kept, revoked, as they were given.
#[tokio::test]
async fn a_grant_is_revoked_once_and_kept_and_its_line_returned() {
    let empty = people().await;
    let maintainer = person(MAINTAINER);
    let factory = board("factory");

    let first = took(&empty, &maintainer, 3, &factory).await;
    let again = took(&empty, &maintainer, 3, &factory).await;
    let none = took(&empty, &maintainer, 9, &factory).await;
    let wide = took(&empty, &person(ADMIN), 4, &Place::Organisation).await;
    let found = [kept(&empty, 3).await, kept(&empty, 4).await];
    empty.remove().await.unwrap();

    let owed = |n| GrantRevoked {
        grant: GrantId::numbered(n),
    };
    assert_eq!(first, Ok(owed(3)));
    assert_eq!(again, Err(NotRevoked::Revoked));
    assert_eq!(none, Err(NotRevoked::NotKept));
    assert_eq!(wide, Ok(owed(4)));
    assert_eq!(
        found,
        [
            FoundGrant::Revoked(line(3, ENGINEER, "engineer", at("factory"))),
            FoundGrant::Revoked(line(4, EVERY_BOARDS, "maintainer", At::Organisation)),
        ]
    );
}

/// A grant that its revoker may not revoke stays live, and whoever may revoke nothing at a place learns nothing of the grants there; one that stands at another place than the one asked is not kept at that one.
///
/// Scenario: `factory`'s engineer revokes the grant 2 at `factory`, and then the grant 9, which nobody gave; the organisation's maintainer revokes the administrator's grant 1 at the organisation; `factory`'s maintainer revokes the grant 4, which stands at the organisation, at `factory`, and then at the organisation; each of the grants 1, 2 and 4 is read.
///
/// Expected behavior:
/// - the engineer is refused at Given for want of `grant.revoke`, alike for both grants;
/// - the organisation's maintainer would revoke more than they hold, by `card.signoff`;
/// - the grant 4 is not kept at `factory`, and at the organisation the maintainer is refused for want of `grant.revoke`;
/// - the three are live, as they were given.
#[tokio::test]
async fn a_grant_that_its_revoker_may_not_revoke_stays_live() {
    let empty = people().await;
    let factory = board("factory");
    let mut met = Vec::new();
    for (revoker, n, place) in [
        (ENGINEER, 2, &factory),
        (ENGINEER, 9, &factory),
        (EVERY_BOARDS, 1, &Place::Organisation),
        (MAINTAINER, 4, &factory),
        (MAINTAINER, 4, &Place::Organisation),
    ] {
        met.push(took(&empty, &person(revoker), n, place).await);
    }
    let found = [
        kept(&empty, 1).await,
        kept(&empty, 2).await,
        kept(&empty, 4).await,
    ];
    empty.remove().await.unwrap();

    let (admin, maintainer) = (DefaultRole::Admin, DefaultRole::Maintainer);
    let revoking = Permission::GrantRevoke;
    let lacking = |ask| NotRevoked::Refused(refused(Step::Given, revoking, Missing::Grant, ask));
    let exceeds = refused(
        Step::Given,
        Permission::CardSignoff,
        Missing::Exceeds,
        &[admin],
    );
    assert_eq!(
        met,
        [
            lacking(&[maintainer, admin]),
            lacking(&[maintainer, admin]),
            NotRevoked::Refused(exceeds),
            NotRevoked::NotKept,
            lacking(&[admin]),
        ]
        .map(Err)
    );
    assert_eq!(
        found,
        [
            FoundGrant::Live(line(1, ADMIN, "admin", At::Organisation)),
            FoundGrant::Live(line(2, MAINTAINER, "maintainer", at("factory"))),
            FoundGrant::Live(line(4, EVERY_BOARDS, "maintainer", At::Organisation)),
        ]
    );
}

/// A role whose id is no default role's is neither given nor revoked, since what it gives cannot be judged.
///
/// Scenario: the administrator gives `auditor` at the organisation, as the grant 11; then the grant 12 of `auditor` there, kept by hand as a newer release may keep it, is revoked by the administrator, and read.
///
/// Expected behavior:
/// - each is told that the role is not known;
/// - the grant 11 is not kept, and the grant 12 stays live.
#[tokio::test]
async fn a_role_that_is_not_known_is_neither_given_nor_revoked() {
    let empty = people().await;
    let auditor = line(12, NOBODY, "auditor", At::Organisation);
    by_hand(&empty, slice::from_ref(&auditor)).await;
    let admin = person(ADMIN);

    let given = gave(&empty, &admin, &new(11, "auditor", Place::Organisation)).await;
    let revoked = took(&empty, &admin, 12, &Place::Organisation).await;
    let found = [kept(&empty, 11).await, kept(&empty, 12).await];
    empty.remove().await.unwrap();

    assert_eq!(given, Err(NotGiven::UnknownRole));
    assert_eq!(revoked, Err(NotRevoked::UnknownRole));
    assert_eq!(found, [FoundGrant::NotKept, FoundGrant::Live(auditor)]);
}

/// Of two who give or revoke at once, the second is judged on what the first kept: a maintainer whose grant is being revoked gives nothing by it.
///
/// Scenario: the administrator revokes `factory`'s maintainer's grant 2 in a unit that is not finished; that maintainer gives `viewer` at `factory`, as the grant 11, in another; and the first unit is kept once the second waits.
///
/// Expected behavior:
/// - the maintainer, who holds no grant any more, is refused at Organisation, as `factory` is unknown to them;
/// - the grant 11 is not kept.
#[tokio::test]
async fn of_two_at_once_the_second_is_judged_on_what_the_first_kept() {
    let empty = people().await;
    let store = empty.store_of(&ours());
    let factory = board("factory");
    let (admin, maintainer) = (person(ADMIN), person(MAINTAINER));
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (holding, _) = revoke(
        &store,
        unit,
        &admin,
        &ours(),
        GrantId::numbered(2),
        &factory,
    )
    .await
    .unwrap()
    .unwrap();

    let grant = new(11, "viewer", factory);
    let (given, ()) = empty
        .both(gave(&empty, &maintainer, &grant), async {
            empty.waiting().await;
            empty.finish(holding).await;
        })
        .await;
    let found = kept(&empty, 11).await;
    empty.remove().await.unwrap();

    let unknown = refused(
        Step::Organisation,
        Permission::GrantGive,
        Missing::Resource,
        &[],
    );
    assert_eq!(given, Err(NotGiven::Refused(unknown)));
    assert_eq!(found, FoundGrant::NotKept);
}

/// A caller of another organisation than the store's is misused, for a grant given and for one revoked, before the unit is asked anything.
///
/// Scenario: the administrator, by a credential that names `beta`, gives the grant 11 and revokes the grant 3, each in a unit of the store of `test`; both grants are read.
///
/// Expected behavior:
/// - each is `Misused`;
/// - the grant 11 is not kept, and the grant 3 is live.
#[tokio::test]
async fn a_caller_of_another_organisation_is_misused() {
    let empty = people().await;
    let store = empty.store_of(&ours());
    let beta = organisation("beta");
    let (admin, factory) = (person(ADMIN), board("factory"));
    let grant = new(11, "viewer", factory.clone());

    let unit = empty.begin_now(&ours()).await.unwrap();
    let given = give(&store, unit, &admin, &beta, &grant).await.err();
    let unit = empty.begin_now(&ours()).await.unwrap();
    let id = GrantId::numbered(3);
    let revoked = revoke(&store, unit, &admin, &beta, id, &factory)
        .await
        .err();
    let found = [kept(&empty, 11).await, kept(&empty, 3).await];
    empty.remove().await.unwrap();

    for failure in [given, revoked] {
        assert!(matches!(failure, Some(Failure::Misused(_))), "{failure:?}");
    }
    let engineer = line(3, ENGINEER, "engineer", at("factory"));
    assert_eq!(found, [FoundGrant::NotKept, FoundGrant::Live(engineer)]);
}
