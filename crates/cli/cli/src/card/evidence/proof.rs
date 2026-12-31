// SPDX-License-Identifier: Apache-2.0
//! `card proof`: what ran on a card's change, in each repository, given to the card under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, Proof};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, ListOf, Made, Sending, objects};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A card's proof given, on the server. No command takes a proof off its card: another takes its place, and the card's log keeps each.
pub(crate) const CARD_PROOF: Command = Command {
    words: "card proof",
    says: "Give the proof of the card named after these words, by its id or the card's key: say by `--entries`, a JSON list with an object for each repository, what ran on the card's change there, on which commit and how it ended, or why nothing did, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the proof wrote. The proof takes the place of the one that the card holds, whole: name each repository that the change touches again, on its newest commit, and say a run that failed as one that passed. An engineer's laptop gives a proof, or a build's turn; and it is no leave to land, since nothing reads yet whether a proof is enough.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card proof ABC-1 --entries '[{\"repository\":\"example/widgets\",\"said\":{\"ran\":{\"commit\":\"4b825dc642cb6eb9a060e54bf8d69288fbee4904\",\"command\":\"just verify\",\"ended\":\"passed\"}}}]'",
        "card proof ABC-1 --entries '[{\"repository\":\"example/site\",\"said\":{\"not_run\":{\"reason\":\"Its change is not made yet.\"}}}]' --expect 3",
    ],
    given: "and one card with `--entries`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued(ENTRIES.flag).withheld().required(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The entries of a proof, whose commands and reasons are a card's words, and so withheld.
const ENTRIES: ListOf = ListOf {
    flag: "--entries",
    what: "the entries of a proof",
    least: 1,
    fix: "Give `card proof` `--entries` a JSON list with an object for each repository, one at least, in one word of the line: its `repository`, as `owner/name`, and under `said` either `ran`, with the `commit` whole, the `command` and how it `ended`, `passed` or `failed`, as `[{\"repository\":\"example/widgets\",\"said\":{\"ran\":{\"commit\":\"4b825dc642cb6eb9a060e54bf8d69288fbee4904\",\"command\":\"just verify\",\"ended\":\"passed\"}}}]`; or `not_run`, with the `reason` and, where there is one, the `commit`.",
};

/// Answers `card proof` with what its form read of the words after its own, the card and `--entries`, then `--expect` and `--key` where they are given: what the proof wrote, or the refusal whole. The entries are written as the published language writes them.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(list) = given.value(ENTRIES.flag) else {
        return misread(&CARD_PROOF, &Unread::Missing(ENTRIES.flag));
    };
    let sending = Sending {
        entry: &CARD_PROOF,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Proof(Proof {
                entries: objects(&ENTRIES, list)?,
            }),
            ids: Vec::new(),
        })
    })
}
