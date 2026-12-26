// SPDX-License-Identifier: Apache-2.0
//! A grant's line, read into the grant that the check is handed: its role at its place, and nothing where the program does not know its role or its place.

use firstorder_access_domain::DefaultRole;
use firstorder_access_domain::check::{Allowed, At, Grant, Missing, Step, check};
use serde_json::json;
use wire::Open;
use wire::access::{GrantGiven, GrantId, Permission, RoleId, To};

use crate::checks::{actor, asking, card, grant, open, person, refused};

/// Returns the line that gives the role `role` at `at` to the member numbered 2.
fn given(role: &str, at: At) -> GrantGiven {
    GrantGiven {
        grant: GrantId::numbered(1),
        to: To::Member(actor(2)).into(),
        role: role.parse().unwrap(),
        at: at.into(),
    }
}

/// A grant's line gives the check its role at its place, and an organisation's role given at a board gives nothing there.
///
/// Scenario: three lines are read into grants, each given to the member numbered 2: `engineer` at the board `main`, `admin` at the organisation, and `admin` at the board `main`; with each grant alone, that person asks `card.accept` on a card of the open board `main` and on one of the open board `ops`.
///
/// Expected behavior:
/// - the lines read as an engineer's grant at `main`, an admin's at the organisation and an admin's at `main`;
/// - the engineer's grant is permitted on `main`, allowed by that grant, and refused on `ops` at Organisation, as an unknown resource;
/// - the admin's grant at the organisation is permitted on both;
/// - the admin's grant at `main` is refused on both at Organisation, as an unknown resource, since the organisation's roles are given at the organisation alone.
#[test]
fn a_grants_line_gives_the_check_its_role_at_its_place() {
    let main = At::Board("main".parse().unwrap());
    let engineer = Grant::of(&given("engineer", main.clone()));
    let admin = Grant::of(&given("admin", At::Organisation));
    let misplaced = Grant::of(&given("admin", main.clone()));
    let on_main = card(open("main"), Vec::new());
    let on_ops = card(open("ops"), Vec::new());
    let asked = |grant: &Grant, resource| {
        check(
            &asking(person(2), vec![grant.clone()]),
            Permission::CardAccept,
            resource,
        )
    };

    assert_eq!(
        [&engineer, &admin, &misplaced],
        [
            &Some(grant(DefaultRole::Engineer, main.clone())),
            &Some(grant(DefaultRole::Admin, At::Organisation)),
            &Some(grant(DefaultRole::Admin, main)),
        ]
    );
    let engineer = engineer.unwrap();
    assert_eq!(
        asked(&engineer, &on_main).unwrap().allowed(),
        &Allowed::Grant(engineer.clone())
    );
    assert_eq!(
        refused(&asked(&engineer, &on_ops)),
        Some((Step::Organisation, Missing::Resource))
    );
    let admin = admin.unwrap();
    assert!(asked(&admin, &on_main).is_ok());
    assert!(asked(&admin, &on_ops).is_ok());
    let misplaced = misplaced.unwrap();
    for resource in [&on_main, &on_ops] {
        assert_eq!(
            refused(&asked(&misplaced, resource)),
            Some((Step::Organisation, Missing::Resource))
        );
    }
}

/// A place that the program does not know gives nothing, though the role is one that it knows.
///
/// Scenario: the line that gives `admin` at the organisation is given, in place of its place, `"everywhere"` and then `{"group": "night"}`, each kept as a place that the program does not know, and is read into a grant.
///
/// Expected behavior:
/// - neither line gives a grant.
#[test]
fn a_place_the_program_does_not_know_gives_nothing() {
    let read = [json!("everywhere"), json!({"group": "night"})].map(|place| {
        let mut line = given("admin", At::Organisation);
        line.at = Open::Unknown(place);
        Grant::of(&line)
    });

    assert_eq!(read, [None, None]);
}

/// A role whose id the program does not know gives nothing, and each default role's id reads as that role.
///
/// Scenario: lines that give `auditor`, a role of an organisation's own, and `owner`, which is no default role's id, at the organisation are read into grants; then each default role's id is read as a role.
///
/// Expected behavior:
/// - neither line gives a grant;
/// - each of `admin`, `member`, `maintainer`, `engineer`, `reporter`, `viewer` and `guest` reads as the default role of that id, and no other.
#[test]
fn a_role_the_program_does_not_know_gives_nothing() {
    let unknown = ["auditor", "owner"].map(|role| Grant::of(&given(role, At::Organisation)));
    let read: Vec<Option<DefaultRole>> = [
        "admin",
        "member",
        "maintainer",
        "engineer",
        "reporter",
        "viewer",
        "guest",
    ]
    .iter()
    .map(|id| DefaultRole::read(&id.parse::<RoleId>().unwrap()))
    .collect();

    assert_eq!(unknown, [None, None]);
    assert_eq!(
        read,
        [
            Some(DefaultRole::Admin),
            Some(DefaultRole::Member),
            Some(DefaultRole::Maintainer),
            Some(DefaultRole::Engineer),
            Some(DefaultRole::Reporter),
            Some(DefaultRole::Viewer),
            Some(DefaultRole::Guest),
        ]
    );
}
