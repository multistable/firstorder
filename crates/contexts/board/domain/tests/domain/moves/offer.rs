// SPDX-License-Identifier: Apache-2.0
//! The platform's moves that the board offers, each whole: the table's read, held to its judge, and the offer on a card, held to the board's decision.

use std::num::NonZeroU32;

use firstorder_board_domain::{
    Card, Decision, Held, PLATFORM_MOVES, ROLES, decide_platform, gate, judge_platform_move,
    platform_moves, platform_moves_open,
};
use wire::board::{Holder, LinkAdded, LinkKind, PlatformCommand, Role, Why};
use wire::{Open, Sample};

use super::signoff::by_signoff;
use crate::fixtures::{ada, bug, given, in_role};

/// Returns every move that the platform might send: into each role, for each code of its table.
fn every_move() -> Vec<PlatformCommand> {
    ROLES
        .iter()
        .flat_map(|to| {
            PLATFORM_MOVES
                .iter()
                .flat_map(|row| row.why.iter())
                .map(|why| PlatformCommand::Move { to: *to, why: *why })
        })
        .collect()
}

/// Returns the move into `to` for `why`.
const fn into(to: Role, why: Why) -> PlatformCommand {
    PlatformCommand::Move { to, why }
}

/// The table's read gives a move exactly where the table's judge allows it, for every role, holder, target and code.
///
/// Scenario: for each role, each of the two holders of the platform's table, and each move into any role for any code, the read of the moves open from the role under the holder is compared with the judge of that move.
///
/// Expected behavior:
/// - a move is read as open exactly where the judge allows it, its target with its code.
#[test]
fn the_moves_read_from_the_table_are_those_its_judge_allows() {
    let mut disagreeing = Vec::new();

    for from in ROLES {
        for held in [Held::ByTheProgram, Held::ByAPerson] {
            let open = platform_moves(from, held);
            for command in every_move() {
                let PlatformCommand::Move { to, why } = command;
                let allowed = judge_platform_move(from, to, why, held).is_ok();
                if open.contains(&command) != allowed {
                    disagreeing.push((from, held, command));
                }
            }
        }
    }

    assert_eq!(disagreeing, []);
}

/// The board offers a move on a card exactly where that move, sent through the board's own decision as the platform's, is accepted, for every role, gate, holder, decision, sign-off and duplicate link that a card may carry, and every target and code: so it offers none that would carry a card past a yes that it lacks.
///
/// Scenario: the bug, of its type, which waits for a yes, and of none, put in each role, held by the program, by no one and by a person, carrying nothing decided, a yes or a no, with no sign-off, one that is open and one that passed, and with a link of the kind `duplicate` or none; on each such card, each move into any role for any code is decided as the platform's, and compared with the moves offered on the card. Then the same bug in a role that the program does not know.
///
/// Expected behavior:
/// - a move is offered exactly where it is accepted, its target with its code;
/// - on the card in intake that no one holds, carrying a yes and a duplicate link, `accepted` into waiting to start, and `duplicate` and `withdrawn` into dropped, are offered, and `declined` is not, since no engineer declined it;
/// - nothing is offered on the card in a role that the program does not know.
#[test]
fn the_moves_offered_on_a_card_are_those_that_the_board_accepts() {
    let holders = [
        Holder::Program,
        Holder::NoOne,
        Holder::Person { actor: ada() },
    ];
    let decisions = [
        Decision::Awaited,
        Decision::Accepted {
            brief_revision: Some(NonZeroU32::MIN),
        },
        Decision::Declined,
    ];
    let given = given();
    let untyped = by_signoff().map(|card| Card {
        card_type: None,
        ..card
    });
    let signed = by_signoff().into_iter().chain(untyped);
    let bugs: Vec<Card> = signed
        .flat_map(|card| ROLES.map(|role| in_role(&card, role)))
        .collect();
    let mut disagreeing = Vec::new();

    for bug in &bugs {
        for holder in holders {
            for decision in decisions {
                for links in [Vec::new(), vec![duplicate()]] {
                    let card = carrying(bug.clone(), holder, decision, &links);
                    let offered = platform_moves_open(&card, gate(&card, &given));
                    for command in every_move() {
                        let accepted = decide_platform(&card, &command, &given).is_ok();
                        if offered.contains(&command) != accepted {
                            disagreeing.push((card.clone(), command));
                        }
                    }
                }
            }
        }
    }
    let unread = Card {
        role: Open::Unknown(serde_json::json!("newer")),
        ..bug().0
    };
    let intake = carrying(
        in_role(&bug().0, Role::Intake),
        Holder::NoOne,
        decisions[1],
        &[duplicate()],
    );

    assert_eq!(disagreeing, []);
    assert_eq!(
        platform_moves_open(&intake, gate(&intake, &given)),
        [
            into(Role::WaitingToStart, Why::Accepted),
            into(Role::Dropped, Why::Duplicate),
            into(Role::Dropped, Why::Withdrawn),
        ]
    );
    assert_eq!(platform_moves_open(&unread, gate(&unread, &given)), []);
}

/// Returns a link of the kind `duplicate`.
fn duplicate() -> LinkAdded {
    let mut link = LinkAdded::samples().swap_remove(0);
    link.kind = LinkKind::duplicate();
    link
}

/// Returns `card` held by `holder`, carrying `decision`, and with `added` among its links.
fn carrying(card: Card, holder: Holder, decision: Decision, added: &[LinkAdded]) -> Card {
    let mut links = card.links.clone();
    for link in added {
        links.insert(link.link, link.clone());
    }
    Card {
        holder: Open::Known(holder),
        decision,
        links,
        ..card
    }
}
