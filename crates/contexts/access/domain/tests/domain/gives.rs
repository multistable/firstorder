// SPDX-License-Identifier: Apache-2.0
//! The judgement of a grant's giving, and of its revoking, against the laws of `docs/spec/access.md`: no grant gives more than its giver holds at its place, and whoever could give one there revokes it.

use firstorder_access_domain::DefaultRole;
use firstorder_access_domain::check::{
    Allowed, At, CallerGrants, Missing, Step, Target, give, revoke,
};
use wire::access::{Caller, Permission};

use crate::checks::{actor, asking, at_board, closed, grant, in_acme, person};

/// A board's maintainer gives every role of a board there, and no role of the organisation, nor anything at another board or at the organisation.
///
/// Scenario: a person granted `maintainer` at `main` gives each role of a board at `main`; then `admin` at `main`; then `engineer` at `ops`; then `member` at the organisation.
///
/// Expected behavior:
/// - each role of a board is given at `main`, since a maintainer holds what each of them holds;
/// - `admin` at a board is refused for its place, asking no one;
/// - at `ops` the board is unknown, refused at Organisation; at the organisation, `grant.give` is refused at Given.
#[test]
fn a_maintainer_gives_a_boards_roles_on_their_board_alone() {
    let maintainer = asking(person(2), vec![at_board(DefaultRole::Maintainer, "main")]);
    let main = in_acme(Target::Board(closed("main")));

    for role in DefaultRole::ALL.iter().filter(|role| !role.organisations()) {
        assert!(give(&maintainer, *role, &main).is_ok(), "{role:?}");
    }
    let denied = give(&maintainer, DefaultRole::Admin, &main).unwrap_err();
    assert_eq!((denied.missing, denied.ask), (Missing::Place, Vec::new()));
    let ops = in_acme(Target::Board(closed("ops")));
    assert_eq!(
        give(&maintainer, DefaultRole::Engineer, &ops)
            .unwrap_err()
            .step,
        Step::Organisation
    );
    let denied = give(
        &maintainer,
        DefaultRole::Member,
        &in_acme(Target::Organisation),
    )
    .unwrap_err();
    assert_eq!(
        (denied.step, denied.permission, denied.missing),
        (Step::Given, Permission::GrantGive, Missing::Grant)
    );
}

/// A grant gives no more than its giver holds at its place: a maintainer of the organisation does not give `admin`, which holds what no board's role holds.
///
/// Scenario: a person granted `maintainer` at the organisation gives `admin` at the organisation; then a person granted `admin` there does.
///
/// Expected behavior:
/// - the maintainer is refused as `Exceeds`, naming `card.signoff`, the first permission of the list that `admin` holds and a maintainer lacks, and asking an admin;
/// - the admin gives it.
#[test]
fn a_grant_gives_no_more_than_its_giver_holds_there() {
    let organisation = in_acme(Target::Organisation);
    let maintainer = asking(
        person(2),
        vec![grant(DefaultRole::Maintainer, At::Organisation)],
    );
    let admin = asking(person(3), vec![grant(DefaultRole::Admin, At::Organisation)]);

    let denied = give(&maintainer, DefaultRole::Admin, &organisation).unwrap_err();
    assert_eq!(
        (denied.step, denied.permission, denied.missing, denied.ask),
        (
            Step::Given,
            Permission::CardSignoff,
            Missing::Exceeds,
            vec![DefaultRole::Admin]
        )
    );
    assert!(give(&admin, DefaultRole::Admin, &organisation).is_ok());
}

/// A grant is revoked by whoever could give it there, by the permission to revoke, and by nobody else.
///
/// Scenario: a person granted `maintainer` at `main` revokes a grant of each role of a board at `main`, then of `admin` at `main`, of `engineer` at `ops`, and of `member` at the organisation; a person granted `engineer` at `main` revokes one of `viewer` there; a person granted `maintainer` at the organisation revokes one of `admin` there, and then one granted `admin` there does.
///
/// Expected behavior:
/// - each role of a board is revoked at `main`, and `admin` at the organisation by the admin, each by a permit for `grant.revoke`;
/// - `admin` at a board is refused for its place, `ops` at Organisation as an unknown resource, and the organisation's and the engineer's for `grant.revoke`, at Given;
/// - the organisation's maintainer is refused as `Exceeds`, naming `card.signoff`.
#[test]
fn a_grant_is_revoked_by_whoever_could_give_it_there() {
    let main = in_acme(Target::Board(closed("main")));
    let ops = in_acme(Target::Board(closed("ops")));
    let organisation = in_acme(Target::Organisation);
    let maintainer = asking(person(2), vec![at_board(DefaultRole::Maintainer, "main")]);
    let engineer = asking(person(3), vec![at_board(DefaultRole::Engineer, "main")]);
    let every_boards = asking(
        person(4),
        vec![grant(DefaultRole::Maintainer, At::Organisation)],
    );
    let admin = asking(person(5), vec![grant(DefaultRole::Admin, At::Organisation)]);
    let refused = |asker, role, place| {
        let denied = revoke(asker, role, place).unwrap_err();
        (denied.step, denied.permission, denied.missing)
    };

    for role in DefaultRole::ALL.iter().filter(|role| !role.organisations()) {
        let permit = revoke(&maintainer, *role, &main).unwrap();
        assert_eq!(permit.permission(), Permission::GrantRevoke, "{role:?}");
    }
    let permit = revoke(&admin, DefaultRole::Admin, &organisation).unwrap();
    assert_eq!(permit.permission(), Permission::GrantRevoke);
    let (given, revoking) = (Step::Given, Permission::GrantRevoke);
    assert_eq!(
        refused(&maintainer, DefaultRole::Admin, &main),
        (given, revoking, Missing::Place)
    );
    assert_eq!(
        refused(&maintainer, DefaultRole::Engineer, &ops),
        (Step::Organisation, revoking, Missing::Resource)
    );
    assert_eq!(
        refused(&maintainer, DefaultRole::Member, &organisation),
        (given, revoking, Missing::Grant)
    );
    assert_eq!(
        refused(&engineer, DefaultRole::Viewer, &main),
        (given, revoking, Missing::Grant)
    );
    assert_eq!(
        refused(&every_boards, DefaultRole::Admin, &organisation),
        (given, Permission::CardSignoff, Missing::Exceeds)
    );
}

/// A giver's holding is what their grants give at the place, not what their credential may itself do: an extension that holds `admin` gives a role whose permissions include personal acts.
///
/// Scenario: an extension that declares every permission and holds `admin` at the organisation gives `engineer`, `maintainer` and `admin` at the closed board `main` or at the organisation, where each may be given.
///
/// Expected behavior:
/// - each is given, permitted by the `admin` grant, though each role holds acts that are personal and an extension takes none of them itself.
#[test]
fn an_extension_that_holds_admin_gives_what_admin_holds() {
    let admin = grant(DefaultRole::Admin, At::Organisation);
    let extension = CallerGrants {
        declared: Permission::ALL.iter().copied().collect(),
        ..asking(Caller::Extension { actor: actor(2) }, vec![admin.clone()])
    };

    for (role, place) in [
        (DefaultRole::Engineer, Target::Board(closed("main"))),
        (DefaultRole::Maintainer, Target::Board(closed("main"))),
        (DefaultRole::Admin, Target::Organisation),
    ] {
        let permit = give(&extension, role, &in_acme(place));
        assert_eq!(
            permit.unwrap().allowed(),
            &Allowed::Grant(admin.clone()),
            "{role:?}"
        );
    }
}
