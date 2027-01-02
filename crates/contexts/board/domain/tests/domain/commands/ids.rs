// SPDX-License-Identifier: Apache-2.0
//! Ids that a command makes: each is written once on its card, so that a retry writes nothing twice.

use firstorder_board_domain::{Card, Given, decide, evolve};
use wire::board::{Attach, Command, Comment, Pass, Piece, Role, Split, Tag};
use wire::{Code, Sample as _};

use crate::fixtures::{card_id, engineer, entry, given, holding, id, in_role, now};
use crate::table::{ask, given_for, link, marked};

/// Returns `card` once the engineer's `command`, decided with `given`, is folded into it.
fn after(card: Card, command: &Command, given: &Given) -> Card {
    let written = decide(Some(&card), command, &engineer(), given, now()).unwrap();
    let id = card.id;
    written
        .into_iter()
        .filter(|line| line.card == id)
        .zip(40_u64..)
        .fold(card, |card, (line, seq)| {
            evolve(Some(card), &entry(seq, &engineer(), now(), &line.event)).unwrap()
        })
}

/// Returns a split into pieces of the ids `pieces`.
fn split(pieces: &[u128]) -> Command {
    Command::Split(Split {
        pieces: pieces
            .iter()
            .map(|n| Piece {
                card: id(*n),
                title: format!("Piece {n}"),
            })
            .collect(),
    })
}

/// A command that makes a thing under an id already on the card is refused `duplicate`, whatever the thing: a comment, one that passes held words on, a tag, a link, an ask, a file or a piece; and so is a split that names the card itself, or one piece twice.
///
/// Scenario: the bug of the command table, in working, carries comment 30, the held comment 25, the tag `triage`, link 40 and ask 50; file 500 is attached to it and it is split into piece 101. The engineer then sends each of those again, passes the held comment on as comment 30, a split into the card itself, and a split into piece 102 twice.
///
/// Expected behavior:
/// - each is refused `duplicate`.
#[test]
fn each_id_that_a_command_makes_is_written_once() {
    let attach = Command::Attach(Attach { file: id(500) });
    let stored = given_for("attach");
    let working = in_role(&holding(&marked()), Role::Working);
    let card = after(after(working, &attach, &stored), &split(&[101]), &given());
    let comment = Command::Comment(Comment {
        comment: id(30),
        body: "Go ahead with it.".to_owned(),
        to: None,
        private: None,
        reply_to: None,
    });
    let passing = Command::Pass(Pass {
        comment: id(30),
        ..Pass::sample()
    });
    let tag = Command::Tag(Tag {
        tag: "triage".parse().unwrap(),
    });
    let itself = Command::Split(Split {
        pieces: vec![Piece {
            card: card_id(),
            title: "The card itself".to_owned(),
        }],
    });
    let again = [
        (comment, given()),
        (passing, given()),
        (tag, given()),
        (link(40), given()),
        (ask(50), given()),
        (attach, stored),
        (split(&[101]), given()),
        (itself, given()),
        (split(&[102, 102]), given()),
    ];

    for (command, given) in again {
        let refused = decide(Some(&card), &command, &engineer(), &given, now());

        assert_eq!(refused.unwrap_err().code(), Code::Duplicate, "{command:?}");
    }
}
