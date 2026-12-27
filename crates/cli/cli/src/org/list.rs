// SPDX-License-Identifier: Apache-2.0
//! `org list`: the organisations that a database keeps, a hundred at a time.

use wire::access::{OrganisationId, Organisations};
use wire::{Envelope, Level};

use super::operate::{ID, answered};
use crate::answers::{Answer, Program, misread};
use crate::commands::{Command, Effect};
use crate::words::{Flag, Form, Given, Places, Takes, Unread, Values};

/// The organisations that a database keeps.
pub const ORG_LIST: Command = Command {
    words: "org list",
    says: "List the organisations that the database that `--database` or `FIRSTORDER_DATABASE` names keeps, by ascending id, at most 100, those after the id of `--after` where it is given, writing nothing: each with when it was made and, where it was, removed; and, where more are left, the last id listed.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Three,
    examples: &["org list", "org list --after example"],
    given: "and at most `--after` with an id and `--database` with its address",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag {
                takes: Takes::Value(Values::Written(ID)),
                ..Flag::valued("--after")
            },
            Flag::valued("--database").withheld(),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `org list` with what its form read of the words after its own: the organisations listed, and where more are left the line that lists the next, or the refusal that says why it listed none.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Organisations> {
    let after = given.value("--after").map(str::parse::<OrganisationId>);
    let Ok(after) = after.transpose() else {
        let unread = Unread::NotWritten {
            what: "--after",
            written: ID.as_written,
        };
        return misread(&ORG_LIST, &unread);
    };
    answered(
        &ORG_LIST,
        program,
        given,
        |operate, database| operate.list(database, after.as_ref()),
        |listed| {
            let more = |last: &OrganisationId| {
                ORG_LIST.again(&given.clone().with("--after", last.as_str()))
            };
            listed.after.as_ref().map(more).into_iter().collect()
        },
    )
}
