// SPDX-License-Identifier: Apache-2.0
//! The check of a permission against the laws of `docs/spec/access.md`: its four steps and their order, the laptop's ceiling, grants by board and by organisation, relations, sign-offs and turns.

use std::collections::BTreeSet;

use firstorder_access_domain::check::{
    Allowed, At, Board, CallerGrants, Card, Cited, Denied, Grant, Missing, Resource, Step, Target,
    check,
};
use firstorder_access_domain::{DefaultRole, Relation};
use wire::access::{Caller, Kind, OrganisationId, Permission, Role, Surface, Turn};
use wire::board::{ActorId, BoardId, CardId};

/// Returns the person, the agent or the extension numbered `n`.
pub(crate) const fn actor(n: u8) -> ActorId {
    ActorId::of_bytes([n; 16])
}

/// Returns the organisation named `name`.
pub(crate) fn organisation(name: &str) -> OrganisationId {
    name.parse().unwrap()
}

/// Returns the board `id`, open to the organisation.
pub(crate) fn open(id: &str) -> Board {
    Board {
        id: id.parse::<BoardId>().unwrap(),
        open: true,
    }
}

/// Returns the board `id`, closed to the organisation.
pub(crate) fn closed(id: &str) -> Board {
    Board {
        open: false,
        ..open(id)
    }
}

/// Returns a grant of `role` at `at`.
pub(crate) const fn grant(role: DefaultRole, at: At) -> Grant {
    Grant { role, at }
}

/// Returns a grant of `role` at the board `id`.
pub(crate) fn at_board(role: DefaultRole, id: &str) -> Grant {
    grant(role, At::Board(id.parse().unwrap()))
}

/// Returns `target` in the organisation `acme`.
pub(crate) fn in_acme(target: Target) -> Resource {
    Resource {
        organisation: organisation("acme"),
        target,
    }
}

/// Returns the card numbered 1 on `on`, with `relations`.
pub(crate) fn card(on: Board, relations: Vec<(ActorId, Relation)>) -> Resource {
    in_acme(Target::Card(Card {
        board: on,
        id: CardId::of_bytes([1; 16]),
        relations,
    }))
}

/// Returns `caller` of `acme`, holding `grants`, declaring nothing and citing no one.
pub(crate) fn asking(caller: Caller, grants: Vec<Grant>) -> CallerGrants {
    CallerGrants {
        caller,
        organisation: organisation("acme"),
        grants,
        declared: BTreeSet::new(),
        cited: None,
    }
}

/// Returns the person numbered `n` at the page.
pub(crate) const fn person(n: u8) -> Caller {
    Caller::Person {
        actor: actor(n),
        role: Role::Engineer,
        surface: Surface::Page,
    }
}

/// Returns the laptop's token of the person numbered `n`.
pub(crate) const fn laptop(n: u8) -> Caller {
    Caller::Laptop {
        actor: actor(n),
        role: Role::Owner,
    }
}

/// Returns a build turn of the agent numbered `n` on the card numbered `card`.
const fn turn(n: u8, card: u8) -> Caller {
    Caller::Turn(Turn {
        actor: actor(n),
        kind: Kind::Build,
        card: CardId::of_bytes([card; 16]),
        live: true,
    })
}

/// Returns the step and what is missing of a refusal, or none for a permit.
fn refused(
    judged: &Result<firstorder_access_domain::check::Permit, Denied>,
) -> Option<(Step, Missing)> {
    judged
        .as_ref()
        .err()
        .map(|denied| (denied.step, denied.missing))
}

/// A request that breaks every step is refused by the first, and mending each in turn moves the refusal to the next, until the check permits.
///
/// Scenario: `card.accept`, personal, is asked on a card of the open board `main`: by an extension of another organisation that declares nothing; then of `acme`, with an engineer's grant at `main`; then declaring `card.accept`; then by a person at the page with a viewer's grant alone; then by a person with an engineer's grant.
///
/// Expected behavior:
/// - the refusals are Organisation's, as an unknown resource, then Ceiling's, Personal's and Given's, in that order, as the page's four steps are;
/// - Given's asks a maintainer, then an admin, since an engineer's role, of a board, holds the permission;
/// - the last is a permit, allowed by the engineer's grant, for the person's own actor.
#[test]
fn each_step_refuses_for_its_own_reason_and_in_order() {
    let resource = card(open("main"), Vec::new());
    let extension = Caller::Extension { actor: actor(7) };
    let mut stranger = asking(extension.clone(), Vec::new());
    stranger.organisation = organisation("other");
    let mut declaring = asking(extension, vec![at_board(DefaultRole::Engineer, "main")]);
    let undeclared = refused(&check(&declaring, Permission::CardAccept, &resource));
    declaring.declared = BTreeSet::from([Permission::CardAccept]);
    let viewer = asking(person(2), vec![at_board(DefaultRole::Viewer, "main")]);
    let engineer = asking(person(2), vec![at_board(DefaultRole::Engineer, "main")]);

    assert_eq!(
        refused(&check(&stranger, Permission::CardAccept, &resource)),
        Some((Step::Organisation, Missing::Resource))
    );
    assert_eq!(undeclared, Some((Step::Ceiling, Missing::Ceiling)));
    assert_eq!(
        refused(&check(&declaring, Permission::CardAccept, &resource)),
        Some((Step::Personal, Missing::OwnAct))
    );
    let denied = check(&viewer, Permission::CardAccept, &resource).unwrap_err();
    assert_eq!((denied.step, denied.missing), (Step::Given, Missing::Grant));
    assert_eq!(
        denied.ask,
        vec![DefaultRole::Maintainer, DefaultRole::Admin]
    );
    let permit = check(&engineer, Permission::CardAccept, &resource).unwrap();
    assert_eq!(permit.actor(), actor(2));
    assert_eq!(
        permit.allowed(),
        &Allowed::Grant(at_board(DefaultRole::Engineer, "main"))
    );
}

/// A laptop's token is refused every personal permission and every one of the configuration, even with an admin's grant, but the organisation's first pool; every other permission it is given as its person.
///
/// Scenario: a laptop whose person holds `admin` at the organisation asks each permission of the list on the organisation; then `pool.manage` on the first pool and on the organisation.
///
/// Expected behavior:
/// - a permission that the list calls personal or of the configuration is refused at Ceiling, and every other is permitted;
/// - `pool.manage` on the first pool is permitted, and on the organisation is refused at Ceiling.
#[test]
fn a_laptop_is_refused_personal_and_configuration_permissions_but_the_first_pool() {
    let admin = asking(laptop(3), vec![grant(DefaultRole::Admin, At::Organisation)]);
    let resource = in_acme(Target::Organisation);

    for permission in Permission::ALL {
        let judged = refused(&check(&admin, *permission, &resource));
        let expected = (permission.personal() || permission.configuration())
            .then_some((Step::Ceiling, Missing::Ceiling));
        assert_eq!(judged, expected, "{permission:?}");
    }
    assert!(check(&admin, Permission::PoolManage, &in_acme(Target::FirstPool)).is_ok());
}

/// A grant at a board gives nothing on another board, and the other board's cards are unknown to its holder; a grant at the organisation gives on every board.
///
/// Scenario: for each default role, a person granted it at the board `main` asks each permission on a card and on the board `ops`; then a person granted `maintainer` at the organisation asks `card.edit` on both boards.
///
/// Expected behavior:
/// - every request on `ops` is refused at Organisation, as an unknown resource;
/// - the organisation's maintainer is permitted on both.
#[test]
fn a_boards_grant_gives_nothing_on_another_board() {
    let ops = closed("ops");
    for role in DefaultRole::ALL {
        let holder = asking(person(2), vec![at_board(*role, "main")]);
        for resource in [
            card(ops.clone(), Vec::new()),
            in_acme(Target::Board(ops.clone())),
        ] {
            for permission in Permission::ALL {
                assert_eq!(
                    refused(&check(&holder, *permission, &resource)),
                    Some((Step::Organisation, Missing::Resource)),
                    "{role:?} {permission:?}"
                );
            }
        }
    }
    let maintainer = asking(
        person(2),
        vec![grant(DefaultRole::Maintainer, At::Organisation)],
    );
    for on in [closed("main"), ops] {
        assert!(check(&maintainer, Permission::CardEdit, &card(on, Vec::new())).is_ok());
    }
}

/// The role `member` reads the boards open to the organisation and none closed, and at the organisation reads its policy alone.
///
/// Scenario: a person granted `member` at the organisation asks `card.read` on a card of an open board and of a closed one, then `policy.read` and `lake.read` on the organisation.
///
/// Expected behavior:
/// - the open board's card is permitted, and the closed board's is refused at Organisation, as unknown;
/// - `policy.read` is permitted, and `lake.read` is refused at Given, asking an admin, since only a grant at the organisation gives what has no board.
#[test]
fn a_member_reads_open_boards_and_the_organisations_policy_alone() {
    let member = asking(
        person(2),
        vec![grant(DefaultRole::Member, At::Organisation)],
    );
    let organisation = in_acme(Target::Organisation);

    assert!(
        check(
            &member,
            Permission::CardRead,
            &card(open("main"), Vec::new())
        )
        .is_ok()
    );
    assert_eq!(
        refused(&check(
            &member,
            Permission::CardRead,
            &card(closed("ops"), Vec::new())
        )),
        Some((Step::Organisation, Missing::Resource))
    );
    assert!(check(&member, Permission::PolicyRead, &organisation).is_ok());
    let denied = check(&member, Permission::LakeRead, &organisation).unwrap_err();
    assert_eq!(
        (denied.step, denied.ask),
        (Step::Given, vec![DefaultRole::Admin])
    );
}

/// A relation to a card counts only while its person reads the card's board through a grant, or is a guest there.
///
/// Scenario: a person who reported a card of the closed board `main` asks `card.withdraw`, which the reporter's relation gives and no board's role holds: with no grant; with a viewer's grant at `ops`; with a viewer's grant at `main`; and with a guest's grant at `main`. Then a guest of `main` asks `card.read` on a card that they did not report.
///
/// Expected behavior:
/// - with no grant and with `ops`'s, the card is unknown, refused at Organisation;
/// - with `main`'s viewer or guest grant, the withdrawal is permitted, allowed by the reporter's relation;
/// - the guest is refused another's card at Organisation.
#[test]
fn a_relation_counts_only_with_the_board() {
    let theirs = card(closed("main"), vec![(actor(2), Relation::Reporter)]);
    let reporter = |grants| asking(person(2), grants);

    for grants in [Vec::new(), vec![at_board(DefaultRole::Viewer, "ops")]] {
        assert_eq!(
            refused(&check(&reporter(grants), Permission::CardWithdraw, &theirs)),
            Some((Step::Organisation, Missing::Resource))
        );
    }
    for role in [DefaultRole::Viewer, DefaultRole::Guest] {
        let permit = check(
            &reporter(vec![at_board(role, "main")]),
            Permission::CardWithdraw,
            &theirs,
        );
        assert_eq!(
            permit.unwrap().allowed(),
            &Allowed::Relation(Relation::Reporter)
        );
    }
    let guest = reporter(vec![at_board(DefaultRole::Guest, "main")]);
    assert_eq!(
        refused(&check(
            &guest,
            Permission::CardRead,
            &card(closed("main"), Vec::new())
        )),
        Some((Step::Organisation, Missing::Resource))
    );
}

/// A sign-off is its addressee's or an admin's alone, and a milestone's signature is besides its project's engineer's.
///
/// Scenario: on a card of `main`, a person holding each default role but `admin` at the organisation, and every relation but the addressee's, asks `card.signoff`; then an addressee with a reporter's grant at `main`; then an admin with no relation; then the card's engineer, with a viewer's grant at `main`, asks `plan.sign`.
///
/// Expected behavior:
/// - each of the first is refused at Given, asking an admin alone, since no board's role holds a sign-off;
/// - the addressee is permitted by the relation, and the admin by the grant;
/// - the engineer signs, permitted by the engineer's relation.
#[test]
fn a_signoff_is_its_addressees_or_an_admins_alone() {
    let others: Vec<(ActorId, Relation)> = Relation::ALL
        .iter()
        .filter(|relation| **relation != Relation::Addressee)
        .map(|relation| (actor(2), *relation))
        .collect();
    for role in DefaultRole::ALL
        .iter()
        .filter(|role| **role != DefaultRole::Admin)
    {
        let holder = asking(person(2), vec![grant(*role, At::Organisation)]);
        let resource = card(open("main"), others.clone());
        let denied = check(&holder, Permission::CardSignoff, &resource).unwrap_err();
        assert_eq!(
            (denied.step, denied.ask),
            (Step::Given, vec![DefaultRole::Admin]),
            "{role:?}"
        );
    }
    let asked = card(open("main"), vec![(actor(2), Relation::Addressee)]);
    let addressee = asking(person(2), vec![at_board(DefaultRole::Reporter, "main")]);
    let admin = asking(person(4), vec![grant(DefaultRole::Admin, At::Organisation)]);

    assert_eq!(
        check(&addressee, Permission::CardSignoff, &asked)
            .unwrap()
            .allowed(),
        &Allowed::Relation(Relation::Addressee)
    );
    assert!(check(&admin, Permission::CardSignoff, &asked).is_ok());
    let project = card(open("main"), vec![(actor(2), Relation::Engineer)]);
    let engineer = asking(person(2), vec![at_board(DefaultRole::Viewer, "main")]);
    assert_eq!(
        check(&engineer, Permission::PlanSign, &project)
            .unwrap()
            .allowed(),
        &Allowed::Relation(Relation::Engineer)
    );
}

/// A turn sees its own card alone and does there what its kind declares; a personal act it does only citing a person's words, for an acceptance, a waiver or a withdrawal, as that person.
///
/// Scenario: a build turn on card 1 that declares `card.note` and `card.accept` asks `card.note` on card 1 and on card 2; then `card.accept` on card 1 citing no one, citing a person with an engineer's grant at `main`, and citing a person with a viewer's.
///
/// Expected behavior:
/// - `card.note` on card 1 is permitted by its kind, and card 2 is unknown, refused at Organisation;
/// - the acceptance citing no one is refused at Personal; citing the engineer it is permitted, naming the cited person; citing the viewer, refused at Given.
#[test]
fn a_turn_acts_on_its_own_card_and_as_the_person_it_cites() {
    let declared = BTreeSet::from([Permission::CardNote, Permission::CardAccept]);
    let citing = |cited: Option<Cited>| CallerGrants {
        declared: declared.clone(),
        cited,
        ..asking(turn(5, 1), Vec::new())
    };
    let own = card(open("main"), Vec::new());
    let other = in_acme(Target::Card(Card {
        board: open("main"),
        id: CardId::of_bytes([2; 16]),
        relations: Vec::new(),
    }));
    let speaker = |role| {
        Some(Cited {
            actor: actor(2),
            grants: vec![at_board(role, "main")],
        })
    };

    assert_eq!(
        check(&citing(None), Permission::CardNote, &own)
            .unwrap()
            .allowed(),
        &Allowed::Kind
    );
    assert_eq!(
        refused(&check(&citing(None), Permission::CardNote, &other)),
        Some((Step::Organisation, Missing::Resource))
    );
    assert_eq!(
        refused(&check(&citing(None), Permission::CardAccept, &own)),
        Some((Step::Personal, Missing::OwnAct))
    );
    let permit = check(
        &citing(speaker(DefaultRole::Engineer)),
        Permission::CardAccept,
        &own,
    );
    assert_eq!(permit.unwrap().cited(), Some(actor(2)));
    assert_eq!(
        refused(&check(
            &citing(speaker(DefaultRole::Viewer)),
            Permission::CardAccept,
            &own
        )),
        Some((Step::Given, Missing::Grant))
    );
}
