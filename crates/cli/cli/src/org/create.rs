// SPDX-License-Identifier: Apache-2.0
//! `org create`: an organisation made on a database, with its first admin, and with the policy of a folder and that admin's first token where the line asks for them.

use std::path::PathBuf;

use wire::access::OrgCreated;
use wire::{Effect, Envelope, Level};

use super::list::ORG_LIST;
use super::operate::{ADDRESS, Asked, FirstToken, ID, KeptWith, SERVER, Uncreated};
use crate::answers::{Answer, Program, misread};
use crate::commands::Command;
use crate::database::{DATABASE_LOGIN, database, same_database};
use crate::describe::describe;
use crate::policy;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// An organisation made on a database, with its first admin.
pub const ORG_CREATE: Command = Command {
    words: "org create",
    says: "Make an organisation with its first admin, under the id named after these words, on the database that `--database` or `FIRSTORDER_DATABASE` names, whole or not at all: its log, the default policy, and the person at the address of `--admin`, who is given the role `admin` in it, and with it an owner's part on every card of its boards; with `--policy`, the policy in that folder after the default; with `--first-token` and `--server`, which a line gives together or not at all, that admin's first token, written with that address of the server to that new file, and nowhere else; and give its id and that admin's. With `--database-login token` it logs in there by a token in the place of a password, which it signs with the identity that the cloud gives its workload.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Three,
    examples: &[
        "org create example --admin ada@example.com",
        "org create example --admin ada@example.com --database postgresql://db.example/firstorder",
        "org create example --admin ada@example.com --policy policy --first-token token --server http://127.0.0.1:7171",
    ],
    given: "and one id with `--admin` and its first admin's address",
    form: Form {
        places: Places::These(&[Place::written("id", ID)]),
        flags: &[
            Flag::written("--admin", ADDRESS).required(),
            Flag::valued("--policy"),
            Flag::valued("--first-token").together_with("--server"),
            Flag::written("--server", SERVER).together_with("--first-token"),
            Flag::valued("--database").withheld(),
            DATABASE_LOGIN,
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `org create` with what its form read of the words after its own: the organisation that it made, or the refusal that says why it made none, or that it is not known whether it did: `answer_lost` where the line asks for a first token, which offers `org list` first, since that says it, and `away` where it asks for none, which offers the same line first. A line whose database or folder is wrong is refused before anything connects.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<OrgCreated> {
    let &[id] = given.places.as_slice() else {
        return misread(&ORG_CREATE, &Unread::Places(given.places.len()));
    };
    let Some(admin) = given.value("--admin") else {
        return misread(&ORG_CREATE, &Unread::Missing("--admin"));
    };
    let Ok(id) = id.parse() else {
        return misread(&ORG_CREATE, &ID.unread("id"));
    };
    let Ok(admin) = admin.parse() else {
        return misread(&ORG_CREATE, &ADDRESS.unread("--admin"));
    };
    let first_token = match first_token(given) {
        Ok(first_token) => first_token,
        Err(unread) => return misread(&ORG_CREATE, &unread),
    };
    let args = ORG_CREATE.args(given);
    let database = match database(given, program.database) {
        Ok(database) => database,
        Err(refused) => return refused.envelope(&ORG_CREATE, args, None),
    };
    let policy = match given.value("--policy") {
        Some(folder) => match policy::held(program.judgements, folder) {
            Ok((files, _)) => Some(files),
            Err(refused) => {
                return policy::refused(&ORG_CREATE.line(), *refused, folder, args);
            }
        },
        None => None,
    };
    let with = KeptWith {
        policy,
        first_token,
    };
    match program
        .operate
        .create(&database, &Asked { id, admin }, &with)
    {
        Ok(created) => Envelope::answered(&ORG_CREATE.line(), created, Vec::new()).with_args(args),
        Err(Uncreated::Refused(refused)) => {
            refused.envelope(&ORG_CREATE, args, Some(ORG_CREATE.again(given)))
        }
        Err(Uncreated::Unknown(refused)) => {
            let list = ORG_LIST.again(&same_database(given));
            refused.offering(&ORG_CREATE, args, vec![list, describe()])
        }
    }
}

/// Returns the first token that `given` asks for: the new file that it goes to and the server's address beside it; none where the line asks for none.
///
/// # Errors
///
/// A line that gives one of the two flags alone, or an address that is not written as one, each of which the reader of words refused already.
fn first_token(given: &Given<'_>) -> Result<Option<FirstToken>, Unread> {
    match (given.value("--first-token"), given.value("--server")) {
        (Some(file), Some(server)) => Ok(Some(FirstToken {
            file: PathBuf::from(file),
            server: client::address(server).ok_or_else(|| SERVER.unread("--server"))?,
        })),
        (None, None) => Ok(None),
        (Some(_), None) => Err(Unread::Apart("--first-token", "--server")),
        (None, Some(_)) => Err(Unread::Apart("--server", "--first-token")),
    }
}
