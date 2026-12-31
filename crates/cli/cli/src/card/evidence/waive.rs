// SPDX-License-Identifier: Apache-2.0
//! `card waive`: a check of a card let go, by its name, saying why, under the run's key, expecting the card's revision where it is given, as the server answers it. It is a person's own act, which the server refuses to a laptop's token: the leaf sends what its line says, and says what the server says.

use client::Read;
use wire::board::{Committed, Subject, Waive};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::evidence::check::{NAMING_A_CHECK, check_of};
use crate::card::{EXPECTED, Made, Sending, comment_of, naming_a_comment};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A check of a card let go, on the server. Whoever first set the check may set it again, but the card's log keeps the waiver and its reason, and no command takes one back.
pub(crate) const CARD_WAIVE: Command = Command {
    words: "card waive",
    says: "Waive a check of the card named after these words, by its id or the card's key: let the check of the name of `--check` go, so that it holds nothing up, saying why by `--reason`, and citing by `--cites`, where it is given, the comment in which an engineer says so, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the waiver wrote. It is a person's own act: an engineer waives a check in a session of their own, or a build's turn does that cites an engineer's words, and a laptop's token is refused it, whoever its person is. No one waives `ci`, `signoff` or `approval`.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card waive ABC-1 --check acceptance/2 --reason 'No reader needs the policy column.'",
        "card waive ABC-1 --check acceptance/2 --reason 'As agreed.' --cites 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f",
    ],
    given: "and one card with `--check` and `--reason`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            NAMING_A_CHECK,
            Flag::valued("--reason").withheld().required(),
            naming_a_comment("--cites"),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card waive` with what its form read of the words after its own, the card, `--check` and `--reason`, then `--cites`, `--expect` and `--key` where they are given: what the waiver wrote, or the refusal whole. The check is named as `card check` names it, by its name and the card itself.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(check) = given.value(NAMING_A_CHECK.name) else {
        return misread(&CARD_WAIVE, &Unread::Missing(NAMING_A_CHECK.name));
    };
    let Some(reason) = given.value("--reason") else {
        return misread(&CARD_WAIVE, &Unread::Missing("--reason"));
    };
    let sending = Sending {
        entry: &CARD_WAIVE,
        given,
    };
    sending.sent(program, |_| {
        let cites = given.value("--cites");
        let cites = cites.map(|word| comment_of("--cites", word)).transpose()?;
        Ok(Made {
            command: wire::board::Command::Waive(Waive {
                check: check_of(check)?,
                subject: Subject::Card,
                reason: reason.to_owned(),
                cites,
            }),
            ids: Vec::new(),
        })
    })
}
