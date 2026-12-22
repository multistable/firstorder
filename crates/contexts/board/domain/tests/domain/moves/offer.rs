// SPDX-License-Identifier: Apache-2.0
//! The codes of the platform's moves that the board offers: the table's read, held to its judge, and the offer on a card, held to the board's decision.

use std::num::NonZeroU32;

use firstorder_board_domain::{
    Card, Decision, Held, PLATFORM_MOVES, ROLES, decide_platform, judge_platform_move,
    platform_codes, platform_moves_open,
};
use wire::board::{Holder, LinkAdded, LinkKind, PlatformCommand, Role, Why};
use wire::{Open, Sample};

use crate::fixtures::{ada, bug, given, in_role};

/// Returns the one role that the platform's table moves a card into for `why`.
fn target(why: Why) -> Role {
    let rows: Vec<Role> = PLATFORM_MOVES
        .iter()
        .filter(|row| row.why.contains(&why))
        .map(|row| row.to)
        .collect();
    assert_eq!(rows.len(), 1, "the rows for {why:?}");
    rows[0]
}

/// Returns every code of the platform's table, in its order.
fn codes() -> Vec<Why> {
    PLATFORM_MOVES
        .iter()
        .flat_map(|row| row.why.iter().copied())
        .collect()
}

/// The table's read gives a code exactly where the table's judge allows the move that the code names, for every role, holder and code.
///
/// Scenario: for each role, each of the two holders of the platform's table and each code, the read of the codes open from the role under the holder is compared with the judge of the move from that role into the code's one target, for that code.
///
/// Expected behavior:
/// - each code names one row's target;
/// - a code is read as open exactly where the judge allows its move.
#[test]
fn the_codes_read_from_the_table_are_those_its_judge_allows() {
    let mut disagreeing = Vec::new();

    for from in ROLES {
        for held in [Held::ByTheProgram, Held::ByAPerson] {
            let open = platform_codes(from, held);
            for why in codes() {
                let allowed = judge_platform_move(from, target(why), why, held).is_ok();
                if open.contains(&why) != allowed {
                    disagreeing.push((from, held, why));
                }
            }
        }
    }

    assert_eq!(disagreeing, []);
}

/// The board offers a code on a card exactly where the platform's move for it, sent through the board's own decision, is accepted, for every role, holder, decision and duplicate link that a card may carry.
///
/// Scenario: the bug, put in each role, held by the program, by no one and by a person, carrying nothing decided, a yes or a no, and with a link of the kind `duplicate` or none; on each such card, each code's move into its target is decided as the platform's, and compared with the codes offered on the card. Then the same bug in a role that the program does not know.
///
/// Expected behavior:
/// - a code is offered exactly where its move is accepted;
/// - on the card in intake that no one holds, carrying a yes and a duplicate link, `accepted`, `duplicate` and `withdrawn` are offered, and `declined` is not, since no engineer declined it;
/// - nothing is offered on the card in a role that the program does not know.
#[test]
fn the_codes_offered_on_a_card_are_those_whose_move_the_board_accepts() {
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
    let mut disagreeing = Vec::new();

    for role in ROLES {
        for holder in &holders {
            for decision in decisions {
                for links in [Vec::new(), vec![duplicate()]] {
                    let linked = !links.is_empty();
                    let card = carrying(in_role(&bug().0, role), *holder, decision, &links);
                    let offered = platform_moves_open(&card);
                    for why in codes() {
                        let command = PlatformCommand::Move {
                            to: target(why),
                            why,
                        };
                        let accepted = decide_platform(&card, &command, &given()).is_ok();
                        if offered.contains(&why) != accepted {
                            disagreeing.push((role, *holder, decision, linked, why));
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
        platform_moves_open(&intake),
        [Why::Accepted, Why::Duplicate, Why::Withdrawn]
    );
    assert_eq!(platform_moves_open(&unread), []);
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
