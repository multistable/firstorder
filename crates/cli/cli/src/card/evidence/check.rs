// SPDX-License-Identifier: Apache-2.0
//! `card check`: a check of a card set to where it stands, by its name, under the run's key, expecting the card's revision where it is given, as the server answers it; and the flag that names a check, which `card waive` takes too.

use client::Read;
use wire::board::{Check, CheckName, CheckState, Committed, Subject};
use wire::{Effect, Envelope, Level};

use crate::Refused;
use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending, named, names, refusing};
use crate::commands::Command;
use crate::words::{Choice, Flag, Form, Given, Place, Places, Unread};

/// A check of a card set, on the server. Whoever set it sets it again, but no command takes a check off its card, nor makes another its setter.
pub(crate) const CARD_CHECK: Command = Command {
    words: "card check",
    says: "Set a check on the card named after these words, by its id or the card's key: say by `--state` where the check of the name of `--check` stands, with your words on it in `--detail` and the address to read more at in `--url` where they are given, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the check wrote. The card shows it to each of its readers, and nobody is told of it: say `failed` where an agent is to look and `rejected` where a person is, and put an ask by `card ask` where somebody must act. The stages that the card's tags require it before, as the move into landing or every merge, are kept beside it. Every move into landing or done waits for the check `signoff` to pass, where the card has it, whoever sends the move; no other check holds a move, and no close or merge waits for any. Whoever first sets a check on a card is the only one to set it again, but for `signoff`, which the card's engineer or an owner sets; no agent sets `ci`, `signoff` or `approval`; `waived` is said by `card waive` alone; and no check is named `proof`, since `card proof` says what ran on the card's change.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card check ABC-1 --check acceptance/1 --state passed",
        "card check ABC-1 --check acceptance/1 --state failed --detail 'Two lines are lost.' --url https://example.com/checks/1",
    ],
    given: "and one card with `--check` and `--state`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            NAMING_A_CHECK,
            Flag::one_of("--state", STATE).required(),
            Flag::valued("--detail").withheld(),
            Flag::valued("--url"),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// `--check`, the check that a command sets or lets go, by its name, as [`check_of`] reads it.
pub(crate) const NAMING_A_CHECK: Flag = Flag::valued("--check").required();

/// Where a check may stand.
const STATE: Choice = Choice {
    valid: || names(&STATES),
};

/// Each state of a check of the published language, in its order, `waived` among them, which the board refuses here with what to send instead. The language gives no list of them, so a test holds this one to the states that its contract publishes.
const STATES: [CheckState; 6] = [
    CheckState::Pending,
    CheckState::Passed,
    CheckState::Failed,
    CheckState::Rejected,
    CheckState::Waived,
    CheckState::NotNeeded,
];

/// Returns the check that `word`, the value of `--check`, names.
///
/// # Errors
///
/// The refusal of an empty name, with what to do about it.
pub(crate) fn check_of(word: &str) -> Result<CheckName, Box<Refused>> {
    word.parse().map_err(refusing(
        "Give `--check` the name of a check, as `acceptance/1`.",
    ))
}

/// Answers `card check` with what its form read of the words after its own, the card, `--check` and `--state`, then `--detail`, `--url`, `--expect` and `--key` where they are given: what the check wrote, or the refusal whole. The check is said of the card itself, the one thing that the published language says a check of.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(check) = given.value(NAMING_A_CHECK.name) else {
        return misread(&CARD_CHECK, &Unread::Missing(NAMING_A_CHECK.name));
    };
    let Some(state) = given.value("--state") else {
        return misread(&CARD_CHECK, &Unread::Missing("--state"));
    };
    let Some(state) = named(&STATES, state) else {
        return misread(&CARD_CHECK, &STATE.unread("--state"));
    };
    let sending = Sending {
        entry: &CARD_CHECK,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Check(Check {
                check: check_of(check)?,
                subject: Subject::Card,
                state,
                detail: given.value("--detail").map(ToOwned::to_owned),
                url: given.value("--url").map(ToOwned::to_owned),
            }),
            ids: Vec::new(),
        })
    })
}
