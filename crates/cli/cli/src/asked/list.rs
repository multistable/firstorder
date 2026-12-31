// SPDX-License-Identifier: Apache-2.0
//! `ask list`: a page of the asks that wait for the caller, or of every one that is not settled on the card that the line names, with what is so of the whole list.

use client::{Client, Read};
use wire::board::AsksPage;
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, ended, misread};
use crate::card::by_id;
use crate::commands::Command;
use crate::words::{AFTER, Flag, Form, Given, LIMIT, Places, after_of, limit_of};

/// The asks that wait for the caller, a page at a time.
pub(crate) const ASK_LIST: Command = Command {
    words: "ask list",
    says: "List the asks that wait for you on the open cards that you may read, each with its question, its options and its card, the one put first first, those after the ask that `--after` names where it is given, as many as `--limit` says, and at most 100 where it is left out; and beside them the total, every board that holds one, and the log's last line as they were read. An ask on a card of a board that the policy hides is listed as any other. With `--card`, by its id or its key, list every ask of that card that is not settled, whomever it waits for.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Zero,
    examples: &[
        "ask list",
        "ask list --card ABC-1",
        "ask list --limit 20 --after 120",
    ],
    given: "and at most `--card` with a card's id or its key, `--after` with a line's number, and `--limit` with a whole number from 1 to 100",
    form: Form {
        places: Places::These(&[]),
        flags: &[Flag::valued("--card"), AFTER, LIMIT],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `ask list` with what its form read of the words after its own: a page of the asks, whole as the server wrote it, with what is so of the whole list beside it, and the line that lists the next where more follow; or the refusal whole, of the read of the card that `--card` names by its key or of the list's.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<AsksPage>> {
    let asked = after_of(given).and_then(|after| Ok((after, limit_of(given)?)));
    let (after, limit) = match asked {
        Ok(asked) => asked,
        Err(unread) => return misread(&ASK_LIST, &unread),
    };
    let client = Client::new(program.transport);
    let page =
        by_id(&client, given.value("--card")).and_then(|card| client.asks(card, after, limit));
    ended(&ASK_LIST, given, page, |page| {
        let more = |after| ASK_LIST.again(&given.clone().with(AFTER.name, after));
        page.value.page.after().map(more)
    })
}
