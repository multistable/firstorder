// SPDX-License-Identifier: Apache-2.0
//! Every command of the board, as a turn sends it whose words are held, beside what the same one meets where they are not.

use std::collections::BTreeSet;

use firstorder_board_domain::{Attempt, Card, Given, MayRead};
use serde_json::json;
use wire::Code;
use wire::access::{Caller, Kind};
use wire::board::{
    Addressee, Ask, AskId, AskKind, AskPut, Command, EditComment, Link, Move, Role, Tag, Target,
    WithdrawComment,
};
use wire::log::Event;

use super::{PRIVATE_TOO, ask, asked, comment, folded, investigation, met, team, withdrawing};
use crate::fixtures::{INTERNAL_ALONE, apply, id, in_role, now, turn};
use crate::table::{command_for, given_for, link, marked};

/// Returns a link to `target` of the kind `kind`.
fn linking(kind: &str, target: Target) -> Command {
    Command::Link(Link {
        link: id(41),
        kind: kind.parse().unwrap(),
        target,
    })
}

/// Returns the card that the table of commands marks, worked on, with a build's consult, which stands, and with what an investigation wrote on it while its kind read internal data alone: the comment 60, for everyone; the asks 61, which everyone reads, 62, private for the engineer, and 66, private for the reporter; and 67, private for everyone, which an older release took.
pub(super) fn worked() -> Card {
    let mut seq = 40;
    let private = |n, to| {
        Command::Ask(Ask {
            to,
            private: Some(true),
            ..asked(n, AskKind::Question)
        })
    };
    let written = [
        comment(60, None, None),
        ask(61, AskKind::Question),
        private(62, Addressee::Engineer),
        private(66, Addressee::Reporter),
    ];
    let (build, consult) = (turn(Kind::Build, Attempt::Live), command_for("consult"));
    let start = in_role(&marked(), Role::Working);
    let start = apply(Some(start), &consult, &build, now(), &mut seq).0;
    let card = written.iter().try_fold(start.unwrap(), |card, command| {
        apply(Some(card), command, &investigation(), now(), &mut seq).0
    });
    let card = card.unwrap();
    let older = AskPut {
        ask: id(67),
        to: Addressee::Everyone.into(),
        ..card.asks[&id::<AskId>(62)].put.clone()
    };
    folded(card, &[Event::AskPut(older)])
}

/// Returns what a command met in a few words: the kind of each line that it wrote, `privately` where its words are private; or the code of its refusal.
pub(super) fn told(met: Result<Vec<Event>, Code>) -> String {
    let kind = |event: Event| {
        let private = json!(event)["payload"]["private"] == json!(true);
        let kind = event.kind().to_owned();
        if private {
            format!("{kind} privately")
        } else {
            kind
        }
    };
    match met {
        Ok(events) => events.into_iter().map(kind).collect::<Vec<_>>().join(", "),
        Err(code) => json!(code).as_str().unwrap().to_owned(),
    }
}

/// Returns each command that an investigation may send, as it holds words in one way, with what it writes where its kind reads internal data alone, and where it may read private data.
pub(super) fn rows() -> Vec<(Command, &'static str, &'static str)> {
    let address = || Target::Address("https://example.com/1".to_owned());
    let tag = |tag: &str| {
        Command::Tag(Tag {
            tag: tag.parse().unwrap(),
        })
    };
    let edit = Command::EditComment(EditComment {
        comment: id(60),
        body: "The customer is Example.".to_owned(),
    });
    let asking = Command::Move(Move {
        to: Role::NeedsPerson,
    });
    vec![
        (
            comment(63, None, None),
            "comment.added",
            "comment.added privately, card.assigned, ask.put privately",
        ),
        (
            command_for("handover"),
            "comment.added, handover.given",
            "comment.added privately, card.assigned, ask.put privately, handover.given",
        ),
        (
            ask(64, AskKind::Question),
            "ask.put",
            "card.assigned, ask.put privately",
        ),
        (command_for("note"), "note.added", "note.added privately"),
        (edit, "comment.edited", "bad_request"),
        (
            Command::WithdrawComment(WithdrawComment { comment: id(60) }),
            "comment.withdrawn",
            "comment.withdrawn",
        ),
        (withdrawing(61), "ask.withdrawn", "bad_request"),
        (withdrawing(62), "ask.withdrawn", "ask.withdrawn"),
        (withdrawing(66), "ask.withdrawn", "bad_request"),
        (withdrawing(67), "ask.withdrawn", "bad_request"),
        (tag("later"), "tag.added", "bad_request"),
        (tag("found"), "tag.added", "tag.added"),
        (command_for("untag"), "tag.removed", "tag.removed"),
        (link(41), "link.added", "link.added"),
        (linking("report", address()), "link.added", "bad_request"),
        (
            linking("grew out of", Target::Card(id(400))),
            "link.added",
            "bad_request",
        ),
        (command_for("unlink"), "link.removed", "bad_request"),
        (command_for("attach"), "file.attached", "bad_request"),
        (
            asking,
            "card.moved, card.assigned",
            "card.moved, card.assigned",
        ),
        (command_for("create"), "card.created", "bad_request"),
    ]
}

/// Returns the name of `command`, as it is written.
pub(super) fn named(command: &Command) -> String {
    json!(command)["command"].as_str().unwrap().to_owned()
}

/// Returns the given facts of `command` in a team whose turns may read `may_read`, with the file that it names, where it names one.
pub(super) fn facts(command: &Command, may_read: MayRead) -> Given {
    Given {
        file: given_for(&named(command).replace('-', "_")).file,
        ..team(may_read)
    }
}

/// Each command of an investigation keeps its words as the page's table says: where its kind may read private data, a comment, a hand-over's answer, an ask and a note are kept private, what holds words of its own and has no private form is refused, and what holds none is taken as ever; and of a build, whose kind reads internal data at the most, nothing changes.
///
/// Scenario: on a card that is worked on and has no engineer stand a build's consult, and a comment and four asks of an investigation: one that everyone reads, and one private for each of the card's engineer, its reporter and everyone. An investigation sends each command that it may, in each way that it may hold words, and then every other command of the board; and a build sends them all: first where the policy lets an investigation read internal data alone, and then where it may read private data too.
///
/// Expected behavior:
/// - of an investigation, each writes what its row says, in both;
/// - every other command is refused by one code in both, and a yes and a no to the card by `person_only`, since a turn gives neither;
/// - a build's commands meet the same in both, line for line;
/// - the rows and the others are every command that the board has.
#[test]
fn each_command_of_a_turn_keeps_its_words_as_its_kind_may_read() {
    let card = worked();
    let to = |command: &Command| (named(command) != "create").then_some(&card);
    let answered = |may_read, caller: &Caller| {
        let rows = rows().into_iter();
        rows.map(|(command, ..)| met(to(&command), &command, caller, &facts(&command, may_read)))
            .collect::<Vec<_>>()
    };

    for (may_read, column) in [(INTERNAL_ALONE, 0), (PRIVATE_TOO, 1)] {
        let met = answered(may_read, &investigation());
        for ((command, open, held), met) in rows().into_iter().zip(met) {
            assert_eq!(told(met), [open, held][column], "{command:?}");
        }
    }
    let build = turn(Kind::Build, Attempt::Live);
    assert_eq!(
        answered(PRIVATE_TOO, &build),
        answered(INTERNAL_ALONE, &build)
    );

    let mut said: BTreeSet<String> = rows().iter().map(|(command, ..)| named(command)).collect();
    for name in Command::NAMES
        .iter()
        .filter(|name| !said.contains(**name))
        .copied()
        .collect::<Vec<_>>()
    {
        let command = command_for(&name.replace('-', "_"));
        let met = [INTERNAL_ALONE, PRIVATE_TOO]
            .map(|may_read| met(Some(&card), &command, &investigation(), &team(may_read)));
        assert!(met[0].is_err(), "{name}: say in `rows` what becomes of it");
        assert_eq!(met[0], met[1], "{name}");
        if ["accept", "decline"].contains(&name) {
            assert_eq!(met[0], Err(Code::PersonOnly), "{name}");
        }
        said.insert(name.to_owned());
    }
    assert_eq!(said.len(), Command::NAMES.len());
}
