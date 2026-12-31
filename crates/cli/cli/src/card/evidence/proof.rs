// SPDX-License-Identifier: Apache-2.0
//! `card proof`: what ran on a card's change, in each repository, given to the card under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use serde_json::Value;
use wire::board::{Committed, Proof, ProofEntry};
use wire::{Effect, Envelope, Level};

use crate::Refused;
use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, ListOf, Made, Sending, objects};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A card's proof given, on the server. No command takes a proof off its card: another takes its place, and the card's log keeps each.
pub(crate) const CARD_PROOF: Command = Command {
    words: "card proof",
    says: "Give the proof of the card named after these words, by its id or the card's key: say by `--entries`, a JSON list with an object for each repository, what ran on the card's change there, on which commit and whether it passed, or why nothing ran, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the proof wrote. The proof takes the place of the one that the card holds, whole: name each repository of the change every time, on its newest commit, and say that a run failed where it did. An engineer's laptop gives a proof, or a build's turn; and it is no leave to land, since nothing reads yet whether a proof is enough.",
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
    fix: "Give `card proof` `--entries` a JSON list with an object for each repository, one at least, in one word of the line: its `repository`, as `owner/name`, and under `said` either `ran`, with the `commit` whole, the `command` and how it `ended`, `passed` or `failed`, as `[{\"repository\":\"example/widgets\",\"said\":{\"ran\":{\"commit\":\"4b825dc642cb6eb9a060e54bf8d69288fbee4904\",\"command\":\"just verify\",\"ended\":\"passed\"}}}]`; or `not_run`, with the `reason` and, where there is one, the `commit`. An entry holds nothing beside these.",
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
                entries: entries(list)?,
            }),
            ids: Vec::new(),
        })
    })
}

/// Returns the entries that `list`, the value of `--entries`, writes, in their order, where they say all that it says.
///
/// The published language reads past a field that it does not know, for the sake of a program that is newer than the server. A line is held to more: an entry that says of a run what this program would drop, as that a part of it did not run, or a commit under a name misspelt, would be sent as another proof than the one that its caller gave.
///
/// # Errors
///
/// `usage`, as [`ListOf::unread`] says it, where [`objects`] reads no entries of `list`, and where the entries that it reads, written again, are not `list`'s own value.
fn entries(list: &str) -> Result<Vec<ProofEntry>, Box<Refused>> {
    let entries: Vec<ProofEntry> = objects(&ENTRIES, list)?;
    let given: Option<Value> = serde_json::from_str(list).ok();
    if serde_json::to_value(&entries).ok() == given {
        Ok(entries)
    } else {
        Err(ENTRIES.unread())
    }
}
