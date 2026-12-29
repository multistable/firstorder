// SPDX-License-Identifier: Apache-2.0
//! `card answer`: an ask on a card answered, by its id, with an option, words or both, under the run's key, expecting the card's revision where it is given, as the server answers it. A laptop's token answers a question wherever its person may, and the server refuses it an acceptance, a sign-off and a trial's verdict: the leaf sends each, and says what the server says.

use client::Read;
use wire::board::{Committed, OptionKey};
use wire::{Effect, Envelope, Level};

use crate::Refused;
use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, NAMING_AN_ASK, Sending, Unsent, ask_of, refusing};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// An ask on a card answered, on the server. An answer settles its ask, and no command opens a settled ask again.
pub(crate) const CARD_ANSWER: Command = Command {
    words: "card answer",
    says: "Answer an ask on the card named after these words, by its id or the card's key: settle the ask of `--ask`, by its id, with the option whose key is that of `--option`, with the words of `--words`, or with both, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the answer wrote. A laptop's token answers an ask of the kind `question`, wherever its person may; an acceptance, a sign-off and a trial's verdict are each a person's own act, in a session of their own, and are refused to it.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card answer ABC-1 --ask 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f --option keep",
        "card answer ABC-1 --ask 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f --words 'No reader needs it.'",
    ],
    given: "and one card with `--ask`, and one at least of `--option` and `--words`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            NAMING_AN_ASK,
            Flag::valued("--option"),
            Flag::valued("--words").withheld(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card answer` with what its form read of the words after its own, the card and `--ask`, then `--option`, `--words`, `--expect` and `--key` where they are given: what the answer wrote, or the refusal whole. A line that gives neither an option nor words is refused before any call.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(ask) = given.value(NAMING_AN_ASK.name) else {
        return misread(&CARD_ANSWER, &Unread::Missing(NAMING_AN_ASK.name));
    };
    let sending = Sending {
        entry: &CARD_ANSWER,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Answer(settling(given, ask)?),
            ids: Vec::new(),
        })
    })
}

/// Returns the answer that `given` gives the ask that `ask` names by its id.
///
/// # Errors
///
/// Why the form does not take an ask that is no id, which the program said before the leaf ran; and the refusal of an empty key of an option, or of a line that gives neither an option nor words, with what to do about it.
fn settling(given: &Given<'_>, ask: &str) -> Result<wire::board::Answer, Unsent> {
    let option = given.value("--option").map(str::parse::<OptionKey>);
    let answer = wire::board::Answer {
        ask: ask_of(ask)?,
        option: option.transpose().map_err(refusing(
            "Give `--option` the key of an option that the ask offers, or leave it out and answer with `--words`.",
        ))?,
        words: given.value("--words").map(ToOwned::to_owned),
    };
    if answer.option.is_none() && answer.words.is_none() {
        return Err(Unsent::Refused(Refused::usage(
            "The line gives neither an option nor words.",
            "Give `card answer` `--option` with the key of an option that the ask offers, `--words` with the answer in words, or both.",
        )));
    }
    Ok(answer)
}
