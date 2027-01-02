// SPDX-License-Identifier: Apache-2.0
//! `token list`: a page of the tokens that have not ended, in the order of their ids, each by what whoever may read it is told of it.

use client::{Client, Read};
use wire::access::{TokenId, TokenView};
use wire::{Effect, Envelope, Level, Page};

use crate::answers::{Answer, Program, ended, misread};
use crate::card::{an_id, id_of};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, LIMIT, Places, Unread, Written, limit_of};

/// The tokens that have not ended, a page at a time.
pub(crate) const TOKEN_LIST: Command = Command {
    words: "token list",
    says: "List the tokens of your organisation that have not ended, the laptops', the pools' and the automations', in the order of their ids, those after the one that `--after` names where it is given, as many as `--limit` says, and at most 100 where it is left out: each with its id, its type, whose it is, when it was made and when it ends, and never its text, which was shown once, as it was made. Where you may not read every token, your own alone are listed. `token end` ends one by its id.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Two,
    examples: &[
        "token list",
        "token list --limit 20 --after 00000000-0000-4000-8000-000000000007",
    ],
    given: "and at most `--after` with a token's id, and `--limit` with a whole number from 1 to 100",
    form: Form {
        places: Places::These(&[]),
        flags: &[AFTER, LIMIT],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The token after which a page begins, by its id, as a word of a line, with where to find one.
const LAST: Written = an_id::<TokenId>("as an earlier page gives it under `after`");

/// `--after`, the token after which the page begins, and which a line may leave out.
const AFTER: Flag = Flag::written("--after", LAST);

/// Answers `token list` with what its form read of the words after its own: a page of the tokens, whole as the server wrote it, and the line that lists the next where more follow; or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Page<TokenView>>> {
    let (after, limit) = match asked(given) {
        Ok(asked) => asked,
        Err(unread) => return misread(&TOKEN_LIST, &unread),
    };
    let page = Client::new(program.transport).tokens(after, limit);
    ended(&TOKEN_LIST, given, page, |page| {
        let more = |after| TOKEN_LIST.again(&given.clone().with(AFTER.name, after));
        page.value.after().map(more)
    })
}

/// Returns what `given` asks for: the token after which the page begins, none where it begins at the first, and how many it lists at the most.
///
/// # Errors
///
/// Why the form does not take a value, which the program said before the leaf ran.
fn asked(given: &Given<'_>) -> Result<(Option<TokenId>, usize), Unread> {
    let after = given.value(AFTER.name);
    let after = after
        .map(|word| id_of(AFTER.name, word, LAST))
        .transpose()?;
    Ok((after, limit_of(given)?))
}
