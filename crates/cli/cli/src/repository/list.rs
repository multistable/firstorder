// SPDX-License-Identifier: Apache-2.0
//! `repository list`: a page of the repositories of the policy in force, each as an object, in the order of their ids.

use client::{Client, Read};
use wire::object::{Id, Object, RepositorySpec};
use wire::{Effect, Envelope, Level, Page};

use super::get::ID;
use crate::answers::{Answer, Program, ended, misread};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, LIMIT, Places, Unread, Written, limit_of};

/// The repositories, a page at a time.
pub(crate) const REPOSITORY_LIST: Command = Command {
    words: "repository list",
    says: "List the repositories that a change may touch, as the policy in force says them, in the order of their ids and not in the order in which a change lands, those after the one that `--after` names where it is given, as many as `--limit` says, and at most 100 where it is left out: each as `repository get` gets it.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::One,
    examples: &["repository list", "repository list --limit 20 --after core"],
    given: "and at most `--after` with a repository's id, and `--limit` with a whole number from 1 to 100",
    form: Form {
        places: Places::These(&[]),
        flags: &[AFTER, LIMIT],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The repository after which a page begins, by its id, as a word of a line, with where to find one.
const LAST: Written = Written {
    found: Some("as an earlier page gives it under `after`"),
    ..ID
};

/// `--after`, the repository after which the page begins, by its id, and which a line may leave out.
const AFTER: Flag = Flag::written("--after", LAST);

/// Answers `repository list` with what its form read of the words after its own: a page of the repositories, whole as the server wrote it, and the line that lists the next where more follow; or the refusal whole.
fn answer(
    program: &Program<'_>,
    given: &Given<'_>,
) -> Envelope<Read<Page<Object<RepositorySpec>>>> {
    let (after, limit) = match asked(given) {
        Ok(asked) => asked,
        Err(unread) => return misread(&REPOSITORY_LIST, &unread),
    };
    let page = Client::new(program.transport).repositories(after.as_ref(), limit);
    ended(&REPOSITORY_LIST, given, page, |page| {
        let more = |after| REPOSITORY_LIST.again(&given.clone().with(AFTER.name, after));
        page.value.after().map(more)
    })
}

/// Returns what `given` asks for: the repository after which the page begins, none where it begins at the first, and how many it lists at the most.
///
/// # Errors
///
/// Why the form does not take a value, which the program said before the leaf ran.
fn asked(given: &Given<'_>) -> Result<(Option<Id>, usize), Unread> {
    let after = given.value(AFTER.name).map(str::parse::<Id>);
    let after = after.transpose().map_err(|_| LAST.unread(AFTER.name))?;
    Ok((after, limit_of(given)?))
}
