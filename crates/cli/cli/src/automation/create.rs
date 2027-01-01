// SPDX-License-Identifier: Apache-2.0
//! `automation create`: an automation of an organisation, made on a database, with the token that it acts by, which goes to a new file.

use std::path::PathBuf;

use wire::access::AutomationMade;
use wire::object::Id;
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::commands::Command;
use crate::database::{DATABASE_LOGIN, answered};
use crate::org::operate::{Automating, FirstToken, ID, SERVER};
use crate::words::{Flag, Form, Given, Place, Places, SLUG, Unread, Written};

/// An automation made on a database, whose token goes to a new file.
pub const AUTOMATION_CREATE: Command = Command {
    words: "automation create",
    says: "Make an automation, a program of an organisation's own, such as its CI, which may change the organisation's configuration with no person present, and acts on no card: under the id named second, in the organisation whose id is named first, on the database that `--database` or `FIRSTORDER_DATABASE` names, whose address is that of the role that owns the tables. Write its token, with the server's address that `--server` gives, to the new file of `--first-token`, which this user alone may read, and nowhere else; and give the organisation, the automation's id and its actor. The token ends 90 days later, or once `token end` ends it sooner, by the id that `token list` gives it, and no command gives the automation another: it is then made anew, under another id. Whoever holds the token may do what the automation may, so keep that file as you keep a password. With `--database-login token` it logs in to the database by a token in the place of a password, which it signs with the identity that the cloud gives its workload.",
    effect: Effect::Writes,
    reversible: false,
    external: true,
    level: Level::Three,
    examples: &[
        "automation create example deploys --first-token token --server http://127.0.0.1:7171",
    ],
    given: "and one org and one id with `--first-token` and a new file for the token, and `--server` and the server's address",
    form: Form {
        places: Places::These(&[
            Place::written("org", ID),
            Place::written("id", AUTOMATIONS_ID),
        ]),
        flags: &[
            Flag::valued(FIRST_TOKEN).required(),
            Flag::written("--server", SERVER).required(),
            Flag::valued("--database").withheld(),
            DATABASE_LOGIN,
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The flag that names the new file.
const FIRST_TOKEN: &str = "--first-token";

/// An automation's id, as a word of a line: any that whoever makes it chooses, so it is not said where one is found.
const AUTOMATIONS_ID: Written = Written {
    how: SLUG,
    reads: |word| word.parse::<Id>().is_ok(),
    found: None,
};

/// Answers `automation create` with what its form read of the words after its own: the automation that it made; or the refusal that says why it made none, or that it is not known whether it did, `answer_lost`, whose fix says how to see which it was.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<AutomationMade> {
    let &[organisation, id] = given.places.as_slice() else {
        return misread(&AUTOMATION_CREATE, &Unread::Places(given.places.len()));
    };
    let Some(file) = given.value(FIRST_TOKEN) else {
        return misread(&AUTOMATION_CREATE, &Unread::Missing(FIRST_TOKEN));
    };
    let Some(server) = given.value("--server") else {
        return misread(&AUTOMATION_CREATE, &Unread::Missing("--server"));
    };
    let Ok(organisation) = organisation.parse() else {
        return misread(&AUTOMATION_CREATE, &ID.unread("org"));
    };
    let Ok(id) = id.parse() else {
        return misread(&AUTOMATION_CREATE, &AUTOMATIONS_ID.unread("id"));
    };
    let Some(server) = client::address(server) else {
        return misread(&AUTOMATION_CREATE, &SERVER.unread("--server"));
    };
    let automating = Automating {
        organisation,
        id,
        first_token: FirstToken {
            file: PathBuf::from(file),
            server,
        },
    };
    answered(
        &AUTOMATION_CREATE,
        program.database,
        given,
        |database| program.operate.automate(database, &automating),
        |_| Vec::new(),
    )
}
