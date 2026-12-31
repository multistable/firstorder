// SPDX-License-Identifier: Apache-2.0
//! `repository get`: one repository of the policy in force, by its id, as the server answers it.

use client::{Client, Read};
use wire::object::{Id, Object, RepositorySpec};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, ended, misread};
use crate::commands::Command;
use crate::words::{Form, Given, Place, Places, Unread, Written};

/// One repository, as an object.
pub(crate) const REPOSITORY_GET: Command = Command {
    words: "repository get",
    says: "Get one repository that a change may touch, the one named after these words by its id, as the policy in force says it: its name and its number at the forge, the named statuses that each of its pulls must pass, whether it merges them through a queue, and what reports its apply; and beside it each value in force that the policy leaves out, with where it comes from. Where that is `forge` no value is given, since the program has not read it there: what the repository then requires is not known, and is never nothing.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::One,
    examples: &["repository get core"],
    given: "and one repository, by its id",
    form: Form {
        places: Places::These(&[Place::written(REPOSITORY, ID)]),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// What the word by place names.
const REPOSITORY: &str = "repository";

/// A repository's id, as a word of a line, with where to find one.
pub(super) const ID: Written = Written {
    how: "[a-z]([a-z0-9-]{0,61}[a-z0-9])?",
    reads: |word| word.parse::<Id>().is_ok(),
    found: Some("as `repository list` gives it under `id`"),
};

/// Answers `repository get` with what its form read of the words after its own, one repository by its id: the object as the server wrote it, with nothing to run next; or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Object<RepositorySpec>>> {
    let &[repository] = given.places.as_slice() else {
        return misread(&REPOSITORY_GET, &Unread::Places(given.places.len()));
    };
    let Ok(repository) = repository.parse::<Id>() else {
        return misread(&REPOSITORY_GET, &ID.unread(REPOSITORY));
    };
    let repository = Client::new(program.transport).repository(&repository);
    ended(&REPOSITORY_GET, given, repository, |_| None)
}
