// SPDX-License-Identifier: Apache-2.0
//! The guards that hold before a command is judged by its own rules: a turn acts on its own card alone, while its attempt runs and the program holds the card.

use firstorder_board_domain::{Attempt, Card, decide};
use wire::access::Kind;
use wire::board::{Command, Comment, Holder, Move, Role};
use wire::{Code, Open};

use crate::fixtures::{ada, bug, given, id, in_role, now, turn};

/// A turn acts on its own card alone, and on it is refused `not_live` once its attempt has ended, then `taken` while a person holds the card.
///
/// Scenario: a build's turn whose card is 100 sends a move into working and a comment, from a live attempt and from an ended one, to card 101, which a person holds; then the same to its own card 100 while a person holds it.
///
/// Expected behavior:
/// - on card 101, each command is refused `not_yours`, whether the attempt runs or has ended;
/// - on its own card, each command of the ended attempt is refused `not_live`, and each of the live one `taken`.
#[test]
fn a_turn_acts_on_its_own_card_alone_and_in_law_1s_order() {
    let held = |card: Card| Card {
        holder: Open::Known(Holder::Person { actor: ada() }),
        ..in_role(&card, Role::WaitingToStart)
    };
    let own = held(bug().0);
    let other = held(Card {
        id: id(101),
        ..bug().0
    });
    let commands = [
        Command::Move(Move {
            to: Role::Working,
            cites: None,
        }),
        Command::Comment(Comment {
            comment: id(30),
            body: "Picked it up.".to_owned(),
            to: None,
            private: None,
            reply_to: None,
        }),
    ];
    let cases = [
        (&other, Attempt::Live, Code::NotYours),
        (&other, Attempt::Ended, Code::NotYours),
        (&own, Attempt::Ended, Code::NotLive),
        (&own, Attempt::Live, Code::Taken),
    ];

    for (card, attempt, expected) in cases {
        for command in &commands {
            let caller = turn(Kind::Build, attempt);

            let refused = decide(Some(card), command, &caller, &given(), now());

            assert_eq!(
                refused.unwrap_err().code(),
                expected,
                "{:?}, {attempt:?}: {command:?}",
                card.id
            );
        }
    }
}
