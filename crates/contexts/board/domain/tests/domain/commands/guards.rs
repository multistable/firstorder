// SPDX-License-Identifier: Apache-2.0
//! The guards that hold before a command is judged by its own rules: a turn acts on its own card alone, while its attempt runs and the program holds the card.

use firstorder_board_domain::{Attempt, Card, decide};
use wire::access::Kind;
use wire::board::{Command, Comment, Create, Holder, Move, Role};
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

/// A command to a card that the log does not hold is refused `no_card` before a turn's guards, and a turn's create, which makes a card, is held to its live attempt alone.
///
/// Scenario: a build's turn, live and then ended, comments on card 101, which the log does not hold; an investigation's turn, live and then ended, creates card 102, which is not its own.
///
/// Expected behavior:
/// - both comments are refused `no_card`;
/// - the live turn's create writes `card.created` of card 102, and the ended turn's is refused `not_live`.
#[test]
fn a_command_to_no_card_and_a_turns_create_meet_their_own_guards() {
    let comment = Command::Comment(Comment {
        comment: id(30),
        body: "Picked it up.".to_owned(),
        to: None,
        private: None,
        reply_to: None,
    });
    let create = Command::Create(Create {
        id: id(102),
        title: "The import drops the first line".to_owned(),
        body: None,
        r#type: Some("bug".parse().unwrap()),
        priority: None,
        tags: Vec::new(),
        board: None,
        from: None,
        take: None,
        channel: None,
    });
    let met = |command: &Command, kind, attempt| {
        decide(None, command, &turn(kind, attempt), &given(), now())
    };

    let live_comment = met(&comment, Kind::Build, Attempt::Live);
    let ended_comment = met(&comment, Kind::Build, Attempt::Ended);
    let created = met(&create, Kind::Investigate, Attempt::Live);
    let late = met(&create, Kind::Investigate, Attempt::Ended);

    assert_eq!(live_comment.unwrap_err().code(), Code::NoCard);
    assert_eq!(ended_comment.unwrap_err().code(), Code::NoCard);
    let written = created.unwrap();
    assert_eq!(
        (written.len(), written[0].card, written[0].event.kind()),
        (1, id(102), "card.created")
    );
    assert_eq!(late.unwrap_err().code(), Code::NotLive);
}
