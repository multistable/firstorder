// SPDX-License-Identifier: Apache-2.0
//! The table of yes and no on the page: every way a card leaves a role that waits for a yes, from each sort of caller, through `decide` and the fold.

use std::num::NonZeroU32;

use firstorder_board_domain::{Attempt, Author, Card, Decision};
use serde_json::json;
use wire::Code;
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Accept, Close, Closing, Command, Comment, CommentId, Decline, Link, LinkKind, Move, Role,
    SetOwner, Take, Target, Why,
};
use wire::log::Event;

use self::rows::{FROM_INTAKE, FROM_WAITING};
use crate::fixtures::{
    ada, apply, create_bug, decided, engineer, grace, id, now, person, platform_decided, reporter,
    turn,
};

mod rows;

/// A sort of caller of the table: who sends, on which card, and the comment that a turn cites, with its author's sort.
struct Column {
    /// Who sends.
    caller: Caller,
    /// Whether it acts on the card that the engineer grace may withdraw, else on the one that the reporter may.
    on_graces: bool,
    /// The comment that it cites, and its author's sort.
    cites: Option<(u128, PersonRole)>,
}

/// Returns each sort of caller, in the order of the table's columns: an engineer; the reporter; grace, a reporter who is an engineer, on her own card; each one's laptop; a build's turn on its own right, citing an engineer, and citing the reporter; an extension; and the platform.
fn columns() -> [Column; 11] {
    let laptop = |actor, role| Caller::Laptop { actor, role };
    let build = || turn(Kind::Build, Attempt::Live);
    let column = |caller, on_graces, cites| Column {
        caller,
        on_graces,
        cites,
    };
    [
        column(engineer(), false, None),
        column(person(reporter(), PersonRole::Reporter), false, None),
        column(person(grace(), PersonRole::Engineer), true, None),
        column(laptop(ada(), PersonRole::Engineer), false, None),
        column(laptop(reporter(), PersonRole::Reporter), false, None),
        column(laptop(grace(), PersonRole::Engineer), true, None),
        column(build(), false, None),
        column(build(), false, Some((33, PersonRole::Engineer))),
        column(build(), false, Some((32, PersonRole::Reporter))),
        column(Caller::Extension { actor: id(60) }, false, None),
        column(the_platform(), false, None),
    ]
}

/// Returns the platform, as the fixtures' platform moves are sent.
fn the_platform() -> Caller {
    Caller::Platform { actor: id(70) }
}

/// How the person of a column who may withdraw the card came to be so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// They reported the card, and own it.
    Reporting,
    /// A guest reported the card, and ada gave it to them.
    Owning,
}

/// Returns the bug that `withdrawer` may withdraw as `by` says, awaiting a decision in intake, with their comment 32, ada's comment 33 and a link of the kind `duplicate`.
fn waiting(withdrawer: &Caller, by: By) -> Card {
    let mut seq = 0;
    let said = |n| {
        Command::Comment(Comment {
            comment: id(n),
            body: "Drop it, or go ahead.".to_owned(),
            to: None,
            private: None,
            reply_to: None,
        })
    };
    let link = Command::Link(Link {
        link: id(20),
        kind: LinkKind::duplicate(),
        target: Target::Card(id(101)),
    });
    let mut card = match by {
        By::Reporting => apply(None, &create_bug(), withdrawer, now(), &mut seq).0,
        By::Owning => {
            let guest = person(id(41), PersonRole::Guest);
            let reported = apply(None, &create_bug(), &guest, now(), &mut seq).0;
            let given = Command::SetOwner(SetOwner {
                owner: *withdrawer.actor(),
            });
            apply(reported, &given, &engineer(), now(), &mut seq).0
        }
    };
    for (command, caller) in [
        (said(32), withdrawer),
        (said(33), &engineer()),
        (link, &engineer()),
    ] {
        card = apply(card, &command, caller, now(), &mut seq).0;
    }
    card.unwrap()
}

/// Returns the commands of the row `row`, citing `cites`: one, or each move that a row naming several roles names; none for a move of the platform's own.
fn commands(row: &str, cites: Option<CommentId>) -> Vec<Command> {
    match row {
        "move into working or landing" => [Role::Working, Role::Landing]
            .into_iter()
            .map(|to| Command::Move(Move { to, cites }))
            .collect(),
        _ => command(row, cites).into_iter().collect(),
    }
}

/// Returns the command of the row `row`, citing `cites`; none for a move of the platform's own, or a row that names several.
fn command(row: &str, cites: Option<CommentId>) -> Option<Command> {
    let first = NonZeroU32::MIN;
    let close = |how| Some(Command::Close(Close { how, words: None }));
    let moving = |to| Some(Command::Move(Move { to, cites }));
    match row {
        "accept" => Some(Command::Accept(Accept {
            brief_revision: first,
            cites,
        })),
        "decline" => Some(Command::Decline(Decline {
            brief_revision: first,
            cites,
            reason: "Not needed any more.".to_owned(),
        })),
        "move into waiting to start" => Some(Command::Move(Move {
            to: Role::WaitingToStart,
            cites,
        })),
        "move into dropped" => Some(Command::Move(Move {
            to: Role::Dropped,
            cites,
        })),
        "move into waiting for a yes" => moving(Role::WaitingForYes),
        "move into intake" => moving(Role::Intake),
        "move into needs a person" => moving(Role::NeedsPerson),
        "move into awaiting sign-off" => moving(Role::AwaitingSignoff),
        "move into done" => moving(Role::Done),
        "close as merged" => close(Closing::Merged),
        "close as data" => close(Closing::Data),
        "close as answer" => close(Closing::Answer),
        "close as duplicate" => close(Closing::Duplicate),
        "close as not planned" => close(Closing::NotPlanned),
        _ => None,
    }
}

/// Returns the way of the row `row` and the engineer ada's act that comes before it, where its name ends in one: `accept` after a yes, `decline` after a no, `take` where a person holds the card.
fn state(row: &str) -> (&str, Option<Command>) {
    let first = NonZeroU32::MIN;
    let acts = [
        (
            ", after a yes",
            Command::Accept(Accept {
                brief_revision: first,
                cites: None,
            }),
        ),
        (
            ", after a no",
            Command::Decline(Decline {
                brief_revision: first,
                cites: None,
                reason: "Not needed any more.".to_owned(),
            }),
        ),
        (", a person holding the card", Command::Take(Take {})),
    ];
    for (suffix, act) in acts {
        if let Some(way) = row.strip_suffix(suffix) {
            return (way, Some(act));
        }
    }
    (row, None)
}

/// Returns the platform's move of the way `way`.
fn platform_move(way: &str) -> (Role, Why) {
    match way {
        "the platform's accepted" => (Role::WaitingToStart, Why::Accepted),
        "the platform's declined" => (Role::Dropped, Why::Declined),
        "the platform's duplicate" => (Role::Dropped, Why::Duplicate),
        "the platform's withdrawn" => (Role::Dropped, Why::Withdrawn),
        "the platform's pull_opened" => (Role::Working, Why::PullOpened),
        "the platform's last_merged" => (Role::Done, Why::LastMerged),
        other => panic!("the table has no way `{other}`"),
    }
}

/// Returns what was met as the table writes it: the kinds written and the decision folded into, or the refusal's code.
fn said(met: Result<(Vec<Event>, Card), Code>) -> String {
    match met {
        Ok((events, card)) => {
            let kinds: Vec<&str> = events.iter().map(Event::kind).collect();
            let decision = match card.decision {
                Decision::Awaited => "awaited",
                Decision::Accepted { brief_revision: _ } => "accepted",
                Decision::Declined => "declined",
            };
            format!("{}={decision}", kinds.join("+"))
        }
        Err(code) => json!(code).as_str().unwrap().to_owned(),
    }
}

/// Returns what the row `row` meets from each sort of caller on the card in `from`, where whoever may withdraw it does so as `by` says, as the table writes it.
fn cells(from: Role, row: &str, by: By) -> String {
    let met: Vec<String> = columns()
        .iter()
        .map(|column| cell(from, row, column, by))
        .collect();
    met.join(" ")
}

/// Returns what the row `row` meets from `column` on the card in `from`, which the column's reporter may withdraw as `by` says, as the table writes it: in waiting for a yes, the card came there by ada's move.
fn cell(from: Role, row: &str, column: &Column, by: By) -> String {
    let (way, before) = state(row);
    let withdrawer = if column.on_graces {
        person(grace(), PersonRole::Engineer)
    } else {
        person(reporter(), PersonRole::Reporter)
    };
    let mut acts: Vec<Command> = Vec::new();
    if from == Role::WaitingForYes {
        acts.push(Command::Move(Move {
            to: Role::WaitingForYes,
            cites: None,
        }));
    }
    acts.extend(before);
    let mut seq = 10;
    let card = acts.iter().fold(waiting(&withdrawer, by), |card, act| {
        apply(Some(card), act, &engineer(), now(), &mut seq)
            .0
            .unwrap()
    });
    let cites = column.cites.map(|(n, _)| id(n));
    let author = Author::Person(column.cites.map_or(PersonRole::Engineer, |(_, role)| role));
    let sent = commands(way, cites);
    if !sent.is_empty() {
        let mut met: Vec<String> = sent
            .iter()
            .map(|command| said(decided(&card, command, &column.caller, author)))
            .collect();
        met.dedup();
        return met.join("|");
    }
    if column.caller != the_platform() {
        return "-".to_owned();
    }
    let (to, why) = platform_move(way);
    said(platform_decided(&card, to, why))
}

/// Every way a card leaves a role that waits for a yes meets, from each sort of caller, the cell of the page's table of yes and no: what it writes and what the card's decision folds into, or its refusal.
///
/// Scenario: the bug that awaits a decision, with its reporter's comment 32, ada's comment 33 and a link of the kind `duplicate`, is sent each command and move of the table by each sort of caller, in intake and in waiting for a yes, where ada's move took it and the round robin gave it its engineer; grace, a reporter who is an engineer, and her laptop act on the same bug that she reported; each way that decides, `accept`, `decline`, a move into waiting to start and a move into dropped, is sent where nothing was decided, after ada's `accept` and after her `decline`, and so are the platform's `accepted` and `declined`; those where a person holds the card follow ada's `take`; a row that names two roles sends a move into each.
///
/// Expected behavior:
/// - each row of [`FROM_INTAKE`] is met in intake, and each of [`FROM_WAITING`] in waiting for a yes, cell for cell, as it is written, by each move that it names.
#[test]
fn every_way_out_of_a_role_that_waits_for_a_yes_meets_its_cell_of_the_table() {
    for (from, rows) in [
        (Role::Intake, FROM_INTAKE),
        (Role::WaitingForYes, FROM_WAITING),
    ] {
        for (row, expected) in rows {
            assert_eq!(
                cells(from, row, By::Reporting),
                *expected,
                "{from:?}: {row}"
            );
        }
    }
}

/// A turn that cites an owner who is an engineer, and who did not report the card, accepts it as one that cites an engineer does, and withdraws it as one that cites the reporter does.
///
/// Scenario: a guest reports the bug, and ada gives it to grace, an engineer, whose comment 32 it carries; in intake and in waiting for a yes, a build's turn that cites that comment sends `accept`, a move into waiting to start and a move into dropped, where nothing was decided and after ada's `decline`.
///
/// Expected behavior:
/// - where nothing was decided, `accept` and the move into waiting to start fold into an accepted card, and the move into dropped leaves it awaiting a decision;
/// - after the no, they are refused `person_only` and `person_acceptance`, and the move into dropped is written, and leaves the card declined.
#[test]
fn a_turn_that_cites_an_owner_who_is_an_engineer_accepts_and_withdraws() {
    let citing = Column {
        caller: turn(Kind::Build, Attempt::Live),
        on_graces: true,
        cites: Some((32, PersonRole::Engineer)),
    };
    let expected = |started: &'static str| {
        [
            ("accept", "card.accepted=accepted"),
            ("accept, after a no", "person_only"),
            ("move into waiting to start", started),
            (
                "move into waiting to start, after a no",
                "person_acceptance",
            ),
            ("move into dropped", "card.moved=awaited"),
            ("move into dropped, after a no", "card.moved=declined"),
        ]
    };
    for (from, rows) in [
        (Role::Intake, expected("card.moved+card.assigned=accepted")),
        (Role::WaitingForYes, expected("card.moved=accepted")),
    ] {
        for (row, cell_of_it) in rows {
            assert_eq!(
                cell(from, row, &citing, By::Owning),
                cell_of_it,
                "{from:?}: {row}"
            );
        }
    }
}

/// An owner who did not report the card meets the reporter's cells of the page's table of yes and no, by themselves, by their laptop and by a turn that cites them, and an owner who is an engineer those of a reporter who is one: owning a card gives its owner the withdrawal, and no other way out of a role that waits for a yes.
///
/// Scenario: a guest reports the bug, and ada gives it to the person who reported it in [`every_way_out_of_a_role_that_waits_for_a_yes_meets_its_cell_of_the_table`], whose comment 32 it then carries; each command and move of that test is sent again, by each sort of caller.
///
/// Expected behavior:
/// - each row of [`FROM_INTAKE`] is met in intake, and each of [`FROM_WAITING`] in waiting for a yes, cell for cell, as it is written.
#[test]
fn an_owner_who_did_not_report_the_card_meets_the_reporters_cells() {
    for (from, rows) in [
        (Role::Intake, FROM_INTAKE),
        (Role::WaitingForYes, FROM_WAITING),
    ] {
        for (row, expected) in rows {
            assert_eq!(cells(from, row, By::Owning), *expected, "{from:?}: {row}");
        }
    }
}
