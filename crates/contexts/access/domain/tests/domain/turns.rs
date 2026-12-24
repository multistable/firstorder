// SPDX-License-Identifier: Apache-2.0
//! The check of a turn's permission against the laws of `docs/spec/access.md`: its own card, a create and the search on its card's board as its kind declares, the words of a person that it cites, and nothing once its attempt has ended. Each kind's table is board's table of commands, as `docs/spec/board.md` states it, handed in as data.

use firstorder_access_domain::check::{
    Allowed, CallerGrants, Card, Cited, Missing, Resource, Step, Target, check,
};
use firstorder_access_domain::{DefaultRole, Relation};
use wire::access::{Caller, Kind, Permission, Turn};
use wire::board::CardId;

use crate::checks::{actor, asking, at_board, card, in_acme, open, refused};

/// What board's table of commands lets a build's turn send, beside reading its card and searching its board: no create, and a split, a check and a waiver.
const BUILD: &[Permission] = &[
    Permission::CardRead,
    Permission::BoardRead,
    Permission::CardMove,
    Permission::CardAccept,
    Permission::CardSplit,
    Permission::CardComment,
    Permission::CardNote,
    Permission::CardTag,
    Permission::CardLink,
    Permission::CardAttach,
    Permission::CardAsk,
    Permission::CardCheck,
    Permission::CardWaive,
];

/// What board's table of commands lets an investigation's turn send, beside reading its card and searching its board: a create, and no split, check or waiver.
const INVESTIGATION: &[Permission] = &[
    Permission::CardRead,
    Permission::BoardRead,
    Permission::CardCreate,
    Permission::CardMove,
    Permission::CardAccept,
    Permission::CardComment,
    Permission::CardNote,
    Permission::CardTag,
    Permission::CardLink,
    Permission::CardAttach,
    Permission::CardAsk,
];

/// Returns a turn of `kind`, of the agent numbered 5, on card 1 of the board `main`, declaring `declared` and citing no one.
fn turn(kind: Kind, declared: &[Permission]) -> CallerGrants {
    let caller = Caller::Turn(Turn {
        actor: actor(5),
        kind,
        card: CardId::of_bytes([1; 16]),
        live: true,
    });
    CallerGrants {
        declared: declared.iter().copied().collect(),
        board: Some("main".parse().unwrap()),
        ..asking(caller, Vec::new())
    }
}

/// Returns a turn of `kind` as [`turn`] makes it, whose attempt has ended.
fn ended(kind: Kind, declared: &[Permission]) -> CallerGrants {
    let caller = Caller::Turn(Turn {
        actor: actor(5),
        kind,
        card: CardId::of_bytes([1; 16]),
        live: false,
    });
    CallerGrants {
        caller,
        ..turn(kind, declared)
    }
}

/// Returns the board `id`, open, as a resource.
fn the_board(id: &str) -> Resource {
    in_acme(Target::Board(open(id)))
}

/// Returns card 2 of the board `id`: a card that is not the turn's.
fn another_card(id: &str) -> Resource {
    in_acme(Target::Card(Card {
        board: open(id),
        id: CardId::of_bytes([2; 16]),
        relations: Vec::new(),
    }))
}

/// A build's turn is refused a create, which its kind's table does not give, and splits its own card, which it does.
///
/// Scenario: a build's turn on card 1 of `main`, declaring what board's table of commands lets a build's turn send, asks `card.create` on `main`, then `card.split` on its own card.
///
/// Expected behavior:
/// - the create is refused at Ceiling, since the table gives a create to anyone but a build's turn;
/// - the split is permitted by its kind.
#[test]
fn a_builds_turn_is_refused_a_create_that_its_table_does_not_give() {
    let build = turn(Kind::Build, BUILD);

    assert_eq!(
        refused(&check(&build, Permission::CardCreate, &the_board("main"))),
        Some((Step::Ceiling, Missing::Ceiling))
    );
    let own = card(open("main"), Vec::new());
    assert_eq!(
        check(&build, Permission::CardSplit, &own)
            .unwrap()
            .allowed(),
        &Allowed::Kind
    );
}

/// An investigation's turn creates a card on its own card's board, and is refused a create on another board as an unknown one.
///
/// Scenario: an investigation's turn on card 1 of `main`, declaring what board's table of commands lets it send, asks `card.create` on `main`, then on `ops`.
///
/// Expected behavior:
/// - the create on `main` is permitted by its kind;
/// - the create on `ops` is refused at Organisation, as an unknown resource, asking no one.
#[test]
fn an_investigations_turn_creates_on_its_own_board_and_is_refused_on_another() {
    let investigation = turn(Kind::Investigate, INVESTIGATION);

    assert_eq!(
        check(&investigation, Permission::CardCreate, &the_board("main"))
            .unwrap()
            .allowed(),
        &Allowed::Kind
    );
    let denied = check(&investigation, Permission::CardCreate, &the_board("ops")).unwrap_err();
    assert_eq!(
        (denied.step, denied.missing, denied.ask),
        (Step::Organisation, Missing::Resource, Vec::new())
    );
}

/// A turn's search answers for its own card's board and is refused another board; on its board, it is given the create and the search alone.
///
/// Scenario: a turn of each kind asks `board.read` on `main` and on `ops`; then a turn that declares every permission asks `card.edit` and `board.manage` on `main`.
///
/// Expected behavior:
/// - each kind's search of `main` is permitted by its kind, and of `ops` is refused at Organisation, as unknown;
/// - the edit and the board's management are refused at Given, asking no one, since a turn is given no grant.
#[test]
fn a_turns_search_answers_for_its_own_board_and_is_refused_another() {
    for (kind, table) in [(Kind::Build, BUILD), (Kind::Investigate, INVESTIGATION)] {
        let searching = turn(kind, table);
        assert!(check(&searching, Permission::BoardRead, &the_board("main")).is_ok());
        assert_eq!(
            refused(&check(&searching, Permission::BoardRead, &the_board("ops"))),
            Some((Step::Organisation, Missing::Resource))
        );
    }
    let declaring = turn(Kind::Build, Permission::ALL);
    for permission in [Permission::CardEdit, Permission::BoardManage] {
        let denied = check(&declaring, permission, &the_board("main")).unwrap_err();
        assert_eq!(
            (denied.step, denied.missing, denied.ask),
            (Step::Given, Missing::Grant, Vec::new())
        );
    }
}

/// A turn is still refused another card's commands and its read: on its own board as not its own, before any other reason, and on another board as unknown.
///
/// Scenario: a build's turn on card 1 of `main` asks `card.note` and `card.read` on card 2 of `main`, then `card.create`, which its table does not give, on card 2 of `main`, then `card.note` on card 2 of `ops`.
///
/// Expected behavior:
/// - each request on card 2 of `main` is refused at Organisation as `OwnCard`, the create included, since law 1 of board's page refuses a turn's command to another card before any other reason;
/// - card 2 of `ops` is refused at Organisation, as unknown.
#[test]
fn a_turn_is_still_refused_another_cards_command() {
    let build = turn(Kind::Build, BUILD);

    for permission in [
        Permission::CardNote,
        Permission::CardRead,
        Permission::CardCreate,
    ] {
        assert_eq!(
            refused(&check(&build, permission, &another_card("main"))),
            Some((Step::Organisation, Missing::OwnCard)),
            "{permission:?}"
        );
    }
    assert_eq!(
        refused(&check(&build, Permission::CardNote, &another_card("ops"))),
        Some((Step::Organisation, Missing::Resource))
    );
}

/// A turn whose attempt has ended is refused at its ceiling, whatever it asks or cites, but its command to another card of its board, which is refused first, as not its own.
///
/// Scenario: an investigation's turn on card 1 of `main` whose attempt has ended, declaring what board's table of commands lets it send, asks `card.note` on card 1, `card.create` and `board.read` on `main`, and `card.accept` on card 1 citing a person who holds an engineer's grant at `main`; then `card.note` on card 2 of `main`.
///
/// Expected behavior:
/// - each of the first four is refused at Ceiling, its live attempt missing, asking no one, though the same turn while live is permitted each;
/// - the note on card 2 of `main` is refused at Organisation as `OwnCard`, as law 1 of board's page refuses a turn's command to another card before any other reason.
#[test]
fn a_turn_whose_attempt_has_ended_is_refused_at_its_ceiling() {
    let own = card(open("main"), Vec::new());
    let engineer = Some(Cited {
        actor: actor(2),
        grants: vec![at_board(DefaultRole::Engineer, "main")],
    });
    let asks = [
        (Permission::CardNote, own.clone(), None),
        (Permission::CardCreate, the_board("main"), None),
        (Permission::BoardRead, the_board("main"), None),
        (Permission::CardAccept, own, engineer),
    ];

    for (permission, on, cited) in asks {
        let live = CallerGrants {
            cited: cited.clone(),
            ..turn(Kind::Investigate, INVESTIGATION)
        };
        let gone = CallerGrants {
            cited,
            ..ended(Kind::Investigate, INVESTIGATION)
        };
        assert!(check(&live, permission, &on).is_ok(), "{permission:?}");
        let denied = check(&gone, permission, &on).unwrap_err();
        assert_eq!(
            (denied.step, denied.missing, denied.ask),
            (Step::Ceiling, Missing::LiveAttempt, Vec::new()),
            "{permission:?}"
        );
    }
    assert_eq!(
        refused(&check(
            &ended(Kind::Investigate, INVESTIGATION),
            Permission::CardNote,
            &another_card("main")
        )),
        Some((Step::Organisation, Missing::OwnCard))
    );
}

/// A personal act a turn does only citing a person's words, for an acceptance, a waiver or a withdrawal, as that person.
///
/// Scenario: a build's turn on card 1 asks `card.accept` on card 1 citing no one, citing a person with an engineer's grant at `main`, and citing a person with a viewer's.
///
/// Expected behavior:
/// - citing no one, it is refused at Personal; citing the engineer, it is permitted, naming the cited person; citing the viewer, it is refused at Given.
#[test]
fn a_turn_acts_as_the_person_it_cites() {
    let own = card(open("main"), Vec::new());
    let citing = |role| CallerGrants {
        cited: Some(Cited {
            actor: actor(2),
            grants: vec![at_board(role, "main")],
        }),
        ..turn(Kind::Build, BUILD)
    };

    assert_eq!(
        refused(&check(
            &turn(Kind::Build, BUILD),
            Permission::CardAccept,
            &own
        )),
        Some((Step::Personal, Missing::OwnAct))
    );
    let permit = check(&citing(DefaultRole::Engineer), Permission::CardAccept, &own);
    assert_eq!(permit.unwrap().cited(), Some(actor(2)));
    assert_eq!(
        refused(&check(
            &citing(DefaultRole::Viewer),
            Permission::CardAccept,
            &own
        )),
        Some((Step::Given, Missing::Grant))
    );
}

/// Citing counts for an acceptance, a waiver and a withdrawal alone: a turn that cites a person's words for any other personal act is refused it.
///
/// Scenario: a turn on card 1 of `main` that declares every permission cites a person who holds an engineer's grant at `main` and reported card 1, and asks `card.accept`, `card.waive` and `card.withdraw` on card 1; then `card.stop` and `card.raise`, personal acts that may not be cited.
///
/// Expected behavior:
/// - each of the three is permitted, naming the cited person: the acceptance and the waiver by the engineer's grant, the withdrawal by the reporter's relation;
/// - `card.stop` and `card.raise` are refused at Personal, though the cited engineer holds both.
#[test]
fn a_turn_cites_a_persons_words_for_three_acts_alone() {
    let reported = card(open("main"), vec![(actor(2), Relation::Reporter)]);
    let citing = CallerGrants {
        cited: Some(Cited {
            actor: actor(2),
            grants: vec![at_board(DefaultRole::Engineer, "main")],
        }),
        ..turn(Kind::Build, Permission::ALL)
    };

    for permission in [
        Permission::CardAccept,
        Permission::CardWaive,
        Permission::CardWithdraw,
    ] {
        let permit = check(&citing, permission, &reported);
        assert_eq!(permit.unwrap().cited(), Some(actor(2)), "{permission:?}");
    }
    for permission in [Permission::CardStop, Permission::CardRaise] {
        assert_eq!(
            refused(&check(&citing, permission, &reported)),
            Some((Step::Personal, Missing::OwnAct)),
            "{permission:?}"
        );
    }
}
