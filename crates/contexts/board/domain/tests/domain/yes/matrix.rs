// SPDX-License-Identifier: Apache-2.0
//! The table of yes and no on the page: every way a card leaves a role that waits for a yes, from each sort of caller, through `decide` and the fold.

use std::num::NonZeroU32;

use firstorder_board_domain::{Attempt, Author, Card, Decision};
use serde_json::json;
use wire::Code;
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Accept, Close, Closing, Command, Comment, CommentId, Decline, Event, Link, LinkKind, Move,
    Role, Take, Target, Why,
};

use crate::fixtures::{
    ada, apply, create_bug, decided, engineer, grace, id, now, person, platform_decided, reporter,
    turn,
};

/// What each way out of a role that waits for a yes meets from each sort of caller of [`columns`], in their order: the kinds of what it writes, joined by `+`, and after `=` the decision that the card holds after it; else its refusal's code; `-` where the caller cannot send it. A row whose name ends in a state is sent after the act that [`state`] gives it.
const MATRIX: &[(&str, &str)] = &[
    (
        "accept",
        "card.accepted=accepted not_yours card.accepted=accepted person_only person_only person_only person_only card.accepted=accepted not_an_engineer not_yours not_yours",
    ),
    (
        "accept, after a yes",
        "duplicate not_yours duplicate person_only person_only person_only person_only duplicate not_an_engineer not_yours not_yours",
    ),
    (
        "accept, after a no",
        "card.accepted=accepted not_yours card.accepted=accepted person_only person_only person_only person_only card.accepted=accepted not_an_engineer not_yours not_yours",
    ),
    (
        "decline",
        "card.declined=declined not_yours card.declined=declined person_only person_only person_only person_only person_only person_only not_yours not_yours",
    ),
    (
        "decline, after a yes",
        "card.declined=declined not_yours card.declined=declined person_only person_only person_only person_only person_only person_only not_yours not_yours",
    ),
    (
        "decline, after a no",
        "duplicate not_yours duplicate person_only person_only person_only person_only person_only person_only not_yours not_yours",
    ),
    (
        "move into waiting to start",
        "card.moved+card.assigned=accepted not_yours card.moved+card.assigned=accepted person_only person_only person_only person_acceptance card.moved+card.assigned=accepted not_an_engineer not_yours not_yours",
    ),
    (
        "move into waiting to start, after a yes",
        "card.moved+card.assigned=accepted not_yours card.moved+card.assigned=accepted person_only person_only person_only person_acceptance card.moved+card.assigned=accepted not_an_engineer not_yours not_yours",
    ),
    (
        "move into waiting to start, after a no",
        "card.moved+card.assigned=accepted not_yours card.moved+card.assigned=accepted person_only person_only person_only person_acceptance card.moved+card.assigned=accepted not_an_engineer not_yours not_yours",
    ),
    (
        "move into waiting for a yes",
        "card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited no_brief not_citable not_citable not_yours not_yours",
    ),
    (
        "move into working or landing",
        "card.moved=awaited not_yours card.moved=awaited card.moved=awaited not_yours card.moved=awaited before_acceptance not_citable not_citable not_yours not_yours",
    ),
    (
        "move into needs a person",
        "card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited before_acceptance not_citable not_citable not_yours not_yours",
    ),
    (
        "move into awaiting sign-off",
        "card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited platform_column not_citable not_citable not_yours not_yours",
    ),
    (
        "move into done",
        "card.moved=awaited not_yours card.moved=awaited card.moved=awaited not_yours card.moved=awaited platform_column not_citable not_citable not_yours not_yours",
    ),
    (
        "move into dropped",
        "card.moved=declined card.moved=awaited card.moved=awaited person_only person_only person_only person_column not_the_reporter card.moved=awaited not_yours not_yours",
    ),
    (
        "move into dropped, after a yes",
        "card.moved=declined card.moved=accepted card.moved=accepted person_only person_only person_only person_column not_the_reporter card.moved=accepted not_yours not_yours",
    ),
    (
        "move into dropped, after a no",
        "card.moved=declined card.moved=declined card.moved=declined person_only person_only person_only person_column not_the_reporter card.moved=declined not_yours not_yours",
    ),
    (
        "close as merged",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as data",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as answer",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as duplicate",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as not planned",
        "before_acceptance not_yours before_acceptance before_acceptance not_yours before_acceptance not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "the platform's accepted",
        "- - - - - - - - - - before_acceptance",
    ),
    (
        "the platform's accepted, after a yes",
        "- - - - - - - - - - card.moved+card.assigned=accepted",
    ),
    (
        "the platform's declined",
        "- - - - - - - - - - no_such_move",
    ),
    (
        "the platform's declined, after a no",
        "- - - - - - - - - - card.moved=declined",
    ),
    (
        "the platform's duplicate",
        "- - - - - - - - - - card.moved=awaited",
    ),
    (
        "the platform's withdrawn",
        "- - - - - - - - - - card.moved=awaited",
    ),
    (
        "the platform's pull_opened",
        "- - - - - - - - - - no_such_move",
    ),
    (
        "the platform's pull_opened, a person holding the card",
        "- - - - - - - - - - card.moved=awaited",
    ),
    (
        "the platform's last_merged",
        "- - - - - - - - - - no_such_move",
    ),
    (
        "the platform's last_merged, a person holding the card",
        "- - - - - - - - - - card.moved=awaited",
    ),
];

/// A sort of caller of the table: who sends, on which card, and the comment that a turn cites, with its author's sort.
struct Column {
    /// Who sends.
    caller: Caller,
    /// Whether it acts on the card that the engineer grace reported, else on the reporter's.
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

/// Returns the bug that `reporter` created, awaiting a decision in intake, with the reporter's comment 32, ada's comment 33 and a link of the kind `duplicate`.
fn waiting(reporter: &Caller) -> Card {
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
    let mut card = apply(None, &create_bug(), reporter, now(), &mut seq).0;
    for (command, by) in [
        (said(32), reporter),
        (said(33), &engineer()),
        (link, &engineer()),
    ] {
        card = apply(card, &command, by, now(), &mut seq).0;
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

/// Returns what the row `row` meets from `column`, as the table writes it.
fn cell(row: &str, column: &Column) -> String {
    let (way, before) = state(row);
    let reporter = if column.on_graces {
        person(grace(), PersonRole::Engineer)
    } else {
        person(reporter(), PersonRole::Reporter)
    };
    let mut card = waiting(&reporter);
    if let Some(act) = before {
        let mut seq = 10;
        card = apply(Some(card), &act, &engineer(), now(), &mut seq)
            .0
            .unwrap();
    }
    let cites = column.cites.map(|(n, _)| id(n));
    let by = Author::Person(column.cites.map_or(PersonRole::Engineer, |(_, role)| role));
    let sent = commands(way, cites);
    if !sent.is_empty() {
        let mut met: Vec<String> = sent
            .iter()
            .map(|command| said(decided(&card, command, &column.caller, by)))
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
/// Scenario: the bug that awaits a decision in intake, with its reporter's comment 32, ada's comment 33 and a link of the kind `duplicate`, is sent each command and move of the table by each sort of caller; grace, a reporter who is an engineer, and her laptop act on the same bug that she reported; each way that decides, `accept`, `decline`, a move into waiting to start and a move into dropped, is sent where nothing was decided, after ada's `accept` and after her `decline`, and so are the platform's `accepted` and `declined`; those where a person holds the card follow ada's `take`; a row that names two roles sends a move into each.
///
/// Expected behavior:
/// - each row of [`MATRIX`] is met, cell for cell, as it is written, by each move that it names.
#[test]
fn every_way_out_of_a_role_that_waits_for_a_yes_meets_its_cell_of_the_table() {
    let columns = columns();

    for (row, expected) in MATRIX {
        let met: Vec<String> = columns.iter().map(|column| cell(row, column)).collect();

        assert_eq!(met.join(" "), *expected, "{row}");
    }
}
