// SPDX-License-Identifier: Apache-2.0
//! The check of a permission against the laws of `docs/spec/access.md`: its four steps and their order, the laptop's ceiling, grants by board and by organisation, relations, sign-offs and turns.

use std::collections::BTreeSet;

use firstorder_access_domain::check::{
    Allowed, At, Board, CallerGrants, Card, Denied, Grant, Missing, Resource, Step, Target, check,
};
use firstorder_access_domain::{DefaultRole, Relation};
use wire::access::{Caller, OrganisationId, Permission, Role, Surface};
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
        board: None,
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

/// Returns the step and what is missing of a refusal, or none for a permit.
pub(crate) fn refused(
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

/// Each step is shown by its one word, as the page names it and a log line writes it.
///
/// Scenario: the four steps are shown as text, in the order in which the check takes them.
///
/// Expected behavior:
/// - they are `organisation`, `ceiling`, `personal` and `given`.
#[test]
fn a_step_is_shown_by_its_word() {
    let steps = [
        Step::Organisation,
        Step::Ceiling,
        Step::Personal,
        Step::Given,
    ];

    assert_eq!(
        steps.map(|step| step.to_string()),
        ["organisation", "ceiling", "personal", "given"]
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

/// A guest sees the board that admitted them, and creates on it, and attaches to their own card there; another board, and another person's card, stay unknown to them.
///
/// Scenario: a person granted `guest` at the closed board `main` asks `card.create` on `main` and on `ops`; then `card.attach` on a card of `main` that they reported, and `card.read` and `card.attach` on a card of `main` that another person reported.
///
/// Expected behavior:
/// - the create on `main` is permitted by the guest's grant, since a board is seen where a grant of the caller gives something there, and the guest's role holds a create;
/// - the create on `ops` is refused at Organisation, as unknown;
/// - the attach to their own card is permitted by the grant, which gives on a card that its holder reported;
/// - another's card is refused at Organisation, as unknown, for a read and for an attach.
#[test]
fn a_guest_creates_on_the_board_that_admitted_them_and_sees_no_other_card() {
    let guest = asking(person(2), vec![at_board(DefaultRole::Guest, "main")]);
    let theirs = card(closed("main"), vec![(actor(2), Relation::Reporter)]);
    let anothers = card(closed("main"), vec![(actor(3), Relation::Reporter)]);

    assert_eq!(
        check(
            &guest,
            Permission::CardCreate,
            &in_acme(Target::Board(closed("main")))
        )
        .unwrap()
        .allowed(),
        &Allowed::Grant(at_board(DefaultRole::Guest, "main"))
    );
    assert_eq!(
        refused(&check(
            &guest,
            Permission::CardCreate,
            &in_acme(Target::Board(closed("ops")))
        )),
        Some((Step::Organisation, Missing::Resource))
    );
    assert_eq!(
        check(&guest, Permission::CardAttach, &theirs)
            .unwrap()
            .allowed(),
        &Allowed::Grant(at_board(DefaultRole::Guest, "main"))
    );
    for permission in [Permission::CardRead, Permission::CardAttach] {
        assert_eq!(
            refused(&check(&guest, permission, &anothers)),
            Some((Step::Organisation, Missing::Resource)),
            "{permission:?}"
        );
    }
}

/// A guest of the organisation, as whoever the policy's people file does not list is, creates on the boards open to it, and has nothing on a closed one, their own card among it, where a guest of that board does.
///
/// Scenario: a person granted `guest` at the organisation asks `card.create` on the board `main`, and `card.comment` on a card of it that they reported, and `card.answer` on one of another person's whose ask is put to them; where `main` is open, and where it is closed; then the same person granted `guest` at `main` too asks the same where it is closed.
///
/// Expected behavior:
/// - on the open board, each is permitted;
/// - on the closed one, each is refused at Organisation, as on a board or a card that is not there;
/// - with the board's own grant, each is permitted again.
#[test]
fn a_guest_of_the_organisation_is_given_nothing_on_a_closed_board() {
    let of_all = grant(DefaultRole::Guest, At::Organisation);
    let met = |grants: &[Grant], on: &Board| {
        let guest = asking(person(2), grants.to_vec());
        let asked = vec![
            (actor(2), Relation::Addressee),
            (actor(3), Relation::Reporter),
        ];
        let reported = vec![(actor(2), Relation::Reporter)];
        [
            (Permission::CardCreate, in_acme(Target::Board(on.clone()))),
            (Permission::CardComment, card(on.clone(), reported)),
            (Permission::CardAnswer, card(on.clone(), asked)),
        ]
        .map(|(permission, resource)| refused(&check(&guest, permission, &resource)))
    };

    let on_open = met(std::slice::from_ref(&of_all), &open("main"));
    let on_closed = met(std::slice::from_ref(&of_all), &closed("main"));
    let of_the_board = met(
        &[of_all, at_board(DefaultRole::Guest, "main")],
        &closed("main"),
    );

    let hidden = Some((Step::Organisation, Missing::Resource));
    assert_eq!(on_open, [None, None, None]);
    assert_eq!(on_closed, [hidden, hidden, hidden]);
    assert_eq!(of_the_board, [None, None, None]);
}

/// A guest's grant gives on a card only where its holder reported it, and not where they hold another relation to it.
///
/// Scenario: a person granted `guest` at `main` asks `card.attach`, which the guest's role holds and the owner's relation does not give, on a card of `main` whose owner they are and which another person reported; then on a card of `main` that they reported.
///
/// Expected behavior:
/// - as the owner, they see the card, since the owner's relation gives `card.read`, and the attach is refused at Given;
/// - as the reporter, the attach is permitted by the guest's grant.
#[test]
fn a_guests_grant_gives_on_a_card_only_where_they_reported_it() {
    let guest = asking(person(2), vec![at_board(DefaultRole::Guest, "main")]);
    let owned = card(
        open("main"),
        vec![(actor(2), Relation::Owner), (actor(3), Relation::Reporter)],
    );
    let reported = card(open("main"), vec![(actor(2), Relation::Reporter)]);

    assert_eq!(
        refused(&check(&guest, Permission::CardAttach, &owned)),
        Some((Step::Given, Missing::Grant))
    );
    assert_eq!(
        check(&guest, Permission::CardAttach, &reported)
            .unwrap()
            .allowed(),
        &Allowed::Grant(at_board(DefaultRole::Guest, "main"))
    );
}

/// Whoever an ask on a card is put to answers it, though the card is hidden from them, and does nothing else there.
///
/// Scenario: a person granted `guest` at the closed board `main`, whom an ask on a card that another person reported is put to, asks each permission on the card, `card.answer` among them; then the same person with no grant at `main` asks `card.answer`.
///
/// Expected behavior:
/// - the answer is permitted, by the addressee's relation, and so is `card.signoff`, which that relation gives where the ask is a sign-off, as is a milestone's `plan.sign`;
/// - every other permission is refused at Organisation, `card.read` and `card.comment` among them, as on a card that is not there;
/// - with no grant at the board, the relation counts for nothing, and the answer is refused so too.
#[test]
fn whoever_an_ask_is_put_to_answers_it_and_does_nothing_else_there() {
    let asked = card(
        closed("main"),
        vec![
            (actor(2), Relation::Addressee),
            (actor(3), Relation::Reporter),
        ],
    );
    let guest = asking(person(2), vec![at_board(DefaultRole::Guest, "main")]);
    let hidden = Some((Step::Organisation, Missing::Resource));

    for permission in Permission::ALL {
        let judged = check(&guest, *permission, &asked);
        if Relation::Addressee.gives().contains(permission) {
            assert_eq!(
                judged.unwrap().allowed(),
                &Allowed::Relation(Relation::Addressee),
                "{permission:?}"
            );
        } else {
            assert_eq!(refused(&judged), hidden, "{permission:?}");
        }
    }
    let nobody = asking(person(2), Vec::new());
    let answer = check(&nobody, Permission::CardAnswer, &asked);
    assert_eq!(refused(&answer), hidden);
}

/// A project's engineer signs its milestone, though the card is hidden from them, and does nothing else there.
///
/// Scenario: a person granted `guest` at the closed board `main`, the engineer of a card that another person reported, asks each permission on the card.
///
/// Expected behavior:
/// - `plan.sign` is permitted, by the engineer's relation;
/// - every other permission is refused at Organisation, as on a card that is not there.
#[test]
fn a_projects_engineer_signs_on_a_card_hidden_from_them_and_does_nothing_else_there() {
    let relations = vec![
        (actor(2), Relation::Engineer),
        (actor(3), Relation::Reporter),
    ];
    let project = card(closed("main"), relations);
    let guest = asking(person(2), vec![at_board(DefaultRole::Guest, "main")]);

    for permission in Permission::ALL {
        let judged = check(&guest, *permission, &project);
        if *permission == Permission::PlanSign {
            let by = Allowed::Relation(Relation::Engineer);
            assert_eq!(judged.unwrap().allowed(), &by);
        } else {
            let hidden = Some((Step::Organisation, Missing::Resource));
            assert_eq!(refused(&judged), hidden, "{permission:?}");
        }
    }
}
