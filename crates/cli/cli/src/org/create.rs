// SPDX-License-Identifier: Apache-2.0
//! `org create`: an organisation made on a database, with its first admin.

use wire::access::OrgCreated;
use wire::{Envelope, Level};

use super::operate::{ADDRESS, Asked, ID, address, answered};
use crate::answers::{Answer, Program, misread};
use crate::commands::{Command, Effect};
use crate::words::{Flag, Form, Given, Place, Places, Takes, Unread, Values};

/// An organisation made on a database, with its first admin.
pub const ORG_CREATE: Command = Command {
    words: "org create",
    says: "Make the organisation of the id named after these words on the database that `--database` or `FIRSTORDER_DATABASE` names, whole or not at all: its log, the default policy, and the person at the address of `--admin`, who may do everything in it; and give its id and its first admin's.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Three,
    examples: &[
        "org create example --admin ada@example.com",
        "org create example --admin ada@example.com --database postgresql://db.example/firstorder",
    ],
    given: "and one id with `--admin` and its first admin's address",
    form: Form {
        places: Places::These(&[Place::written("id", ID)]),
        flags: &[
            Flag {
                takes: Takes::Value(Values::Written(ADDRESS)),
                ..Flag::required("--admin")
            },
            Flag::valued("--database").withheld(),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `org create` with what its form read of the words after its own: the organisation that it made, or the refusal that says why it made none.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<OrgCreated> {
    let &[id] = given.places.as_slice() else {
        return misread(&ORG_CREATE, &Unread::Places(given.places.len()));
    };
    let Some(admin) = given.value("--admin") else {
        return misread(&ORG_CREATE, &Unread::Missing("--admin"));
    };
    let unwritten = |what, written| misread(&ORG_CREATE, &Unread::NotWritten { what, written });
    let Ok(id) = id.parse() else {
        return unwritten("id", ID.as_written);
    };
    let Some(admin) = address(admin) else {
        return unwritten("--admin", ADDRESS.as_written);
    };
    let asked = Asked { id, admin };
    answered(
        &ORG_CREATE,
        program,
        given,
        |operate, database| operate.create(database, &asked),
        |_| Vec::new(),
    )
}
