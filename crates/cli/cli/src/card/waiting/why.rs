// SPDX-License-Identifier: Apache-2.0
//! `card why`: why a card waits, as the server says it, and the one or two commands that may bring the card on.

use std::collections::BTreeMap;

use client::{Client, Read};
use wire::flow::{CardWhy, StateCode};
use wire::{Effect, Envelope, Level, NextAction, Open, Param};

use crate::answers::{Answer, Program, misread};
use crate::asked::list::ASK_LIST;
use crate::card::close::{CARD_CLOSE, closings_with_no_link};
use crate::card::comment::CARD_COMMENT;
use crate::card::moves::CARD_MOVE;
use crate::card::take::CARD_TAKE;
use crate::card::{called, show};
use crate::commands::Command;
use crate::words::{Form, Given, Place, Places, Unread};

/// Why a card waits, on the server.
pub(crate) const CARD_WHY: Command = Command {
    words: "card why",
    says: "Say why the card named after these words waits, by its id or its key: what holds of it, in one sentence and by its code, whom it waits on by their role, the policy's tag or type of card where one decides it, and since when; and, while an agent has the card, when it was last heard to run and what it says that it does.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Zero,
    examples: &["card why ABC-1"],
    given: "and one card",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card why` with what its form read of the words after its own, one card by its id or its key: why it waits, as the server wrote it, with what may bring it on, as [`onward`] says, or the card itself where a newer program wrote the code of its state; or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<CardWhy>> {
    let &[card] = given.places.as_slice() else {
        return misread(&CARD_WHY, &Unread::Places(given.places.len()));
    };
    let why = Client::new(program.transport).why(card);
    let next = (why.as_ref()).map_or_else(
        |_| Vec::new(),
        |why| match &why.value.code {
            Open::Known(code) => onward(card, *code),
            Open::Unknown(_) => vec![show(card)],
        },
    );
    called(
        program,
        &CARD_WHY,
        card,
        why,
        CARD_WHY.args(given),
        next,
        CARD_WHY.again(given),
    )
}

/// Returns what may bring `card` on, or show how it goes, where it is as `code` says: a command that takes the line as it stands, once a placeholder is filled where it has one. None where the card waits on the program alone, or on an admin, whose acts no command does yet. A yes to a card, where it waits for one or stands past the gate without it, its sign-off, and the removal of a tag that the policy declares, but for `paused`, are a person's own act, in a session of theirs, which the board refuses to a laptop's token, whoever its person is. The end of a pause, of a take and of a close, by `card resume`, `card hand-back` and `card reopen`, may be refused too: the board takes each of a laptop only where its own person made the stop, and the answer does not say who did. So the card is shown in each of these cases, and no command is offered that an engineer's laptop would be refused for either reason. Nor is one whose taking depends on what else the answer does not say: a card that was put to a person is shown, since whether it may go on to its work depends on the yes that it has or lacks, which the card's view does not say either, while one that is told to have its yes is offered the move into working; and a close as a duplicate, which needs the card's link to the one that stays, is left out. A reporter's may be refused one, as it is where it takes a card: the answer does not say the role of who asks, so no command is chosen by it.
fn onward(card: &str, code: StateCode) -> Vec<NextAction> {
    match code {
        StateCode::Calling
        | StateCode::Gathering
        | StateCode::NowhereToRun
        | StateCode::LastNotGone
        | StateCode::InLine
        | StateCode::Offline
        | StateCode::NoRoom
        | StateCode::AnotherCalled
        | StateCode::GoneQuiet
        | StateCode::Stopping
        | StateCode::OrganisationPaused
        | StateCode::DeclineUntold
        | StateCode::Late
        | StateCode::StoodStill
        | StateCode::NextStepOwed => Vec::new(),
        StateCode::AtWork
        | StateCode::Taken
        | StateCode::Paused
        | StateCode::HeldByTag
        | StateCode::AwaitsYes
        | StateCode::NoYes
        | StateCode::PutToAPerson
        | StateCode::AwaitsSignoff
        | StateCode::Closed => vec![show(card)],
        StateCode::NobodyAccepts => vec![whole(&CARD_TAKE, &[card])],
        StateCode::HasItsYes => vec![whole(&CARD_MOVE, &[card, "working"])],
        StateCode::AnswerHeld | StateCode::Asked => vec![whole(&ASK_LIST, &["--card", card])],
        StateCode::HandedOn => vec![commenting(card), whole(&CARD_TAKE, &[card])],
        StateCode::NothingNew => vec![commenting(card)],
        StateCode::Landing => {
            let how = Param {
                choices: Some(closings_with_no_link()),
                description: Some("How the card closes.".to_owned()),
                ..Param::default()
            };
            vec![filled(&CARD_CLOSE, &[card, "--how"], "how", how)]
        }
    }
}

/// Returns `command` with `words` after its own, as a next action that runs as it stands.
fn whole(command: &Command, words: &[&str]) -> NextAction {
    NextAction::literal(&command.with(words), command.says)
}

/// Returns `card comment` of `card`, with the words that its caller gives, as a next action.
fn commenting(card: &str) -> NextAction {
    let body = Param {
        description: Some("The words of the comment.".to_owned()),
        ..Param::default()
    };
    filled(&CARD_COMMENT, &[card, "--body"], "body", body)
}

/// Returns `command` with `words` after its own and then a placeholder named `name`, which `param` says what to fill with, as a next action.
fn filled(command: &Command, words: &[&str], name: &str, param: Param) -> NextAction {
    let line = format!("{} <{name}>", command.with(words));
    NextAction {
        params: Some(BTreeMap::from([(name.to_owned(), param)])),
        ..NextAction::literal(&line, command.says)
    }
}
