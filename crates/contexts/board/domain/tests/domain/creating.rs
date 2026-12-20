// SPDX-License-Identifier: Apache-2.0
//! The commands that make cards: a split of an open card into numbered pieces.

use firstorder_board_domain::{Written, decide};
use wire::board::{
    CardCreated, CardSplit, Close, Closing, Command, Event, Holder, Piece, Priority, Role, Split,
};
use wire::{Code, Open};

use crate::fixtures::{apply, bug, card_id, engineer, given, id, in_role, now, reporter};

/// Returns the pieces 101 and 102 of a split.
fn pieces() -> Vec<Piece> {
    vec![
        Piece {
            card: id(101),
            title: "Read the export".to_owned(),
        },
        Piece {
            card: id(102),
            title: "Write the export".to_owned(),
        },
    ]
}

/// Returns the `card.created` of the piece `n`, titled `title` and numbered `number`, as a split of the working bug makes it.
fn piece(n: u128, title: &str, number: u32) -> Written {
    Written {
        card: id(n),
        event: Event::CardCreated(CardCreated {
            id: id(n),
            board: "fo".parse().unwrap(),
            number: std::num::NonZeroU32::new(number).unwrap(),
            title: title.to_owned(),
            body: String::new(),
            r#type: Some("bug".parse().unwrap()),
            priority: Priority::try_from(0).unwrap(),
            reporter: reporter(),
            engineer: None,
            holder: Open::Known(Holder::Program),
            role: Open::Known(Role::Working),
            from: Some(card_id()),
        }),
    }
}

/// A split is made of an open card alone, and its pieces are new cards that take the given number and the numbers after it, one each, in their order.
///
/// Scenario: the bug, working, is split by an engineer into pieces 101 and 102, with the number 7 given; the bug closed as merged is split the same way.
///
/// Expected behavior:
/// - the open bug's split writes `card.split` of both pieces about the bug, then `card.created` of piece 101, numbered 7, and of piece 102, numbered 8, each about itself, in the bug's role, with its board, type, priority, reporter, engineer and holder, grown out of it;
/// - the closed bug's split is refused `no_such_move`.
#[test]
fn a_split_makes_numbered_pieces_of_an_open_card_alone() {
    let split = Command::Split(Split { pieces: pieces() });
    let working = in_role(&bug().0, Role::Working);
    let mut seq = 10;
    let close = Command::Close(Close {
        how: Closing::Merged,
        words: None,
    });
    let closed = apply(Some(working.clone()), &close, &engineer(), now(), &mut seq)
        .0
        .unwrap();

    let written = decide(Some(&working), &split, &engineer(), &given(), now());
    let refused = decide(Some(&closed), &split, &engineer(), &given(), now());

    assert_eq!(
        written.unwrap(),
        [
            Written {
                card: card_id(),
                event: Event::CardSplit(CardSplit { pieces: pieces() }),
            },
            piece(101, "Read the export", 7),
            piece(102, "Write the export", 8),
        ]
    );
    assert_eq!(refused.unwrap_err().code(), Code::NoSuchMove);
}
