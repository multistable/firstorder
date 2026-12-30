// SPDX-License-Identifier: Apache-2.0
//! `org invite`: the code by which an organisation's first admin, or another member of it, signs in for the first time, made on a database and written to a new file.

use std::path::PathBuf;

use wire::access::OrgInvited;
use wire::policy::Email;
use wire::{Effect, Envelope, Level, NextAction, Param};

use super::operate::{ADDRESS, ID, Inviting};
use crate::answers::{Answer, Program, misread};
use crate::commands::Command;
use crate::database::{DATABASE_LOGIN, answered};
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A member invited on a database, by a code that goes to a new file.
pub const ORG_INVITE: Command = Command {
    words: "org invite",
    says: "Invite the first admin of the organisation whose id is named after these words, or, with `--member`, the member at that address, to sign in for the first time, on the database that `--database` or `FIRSTORDER_DATABASE` names: make a code, write it to the new file of `--code`, which this user alone may read, and nowhere else, and give whom it invited, that file, and when the code ends, 7 days later. Hand them the file by a way of your own. Where it is lost, run it again with a new one: that makes a new code, and the one before it is refused from then on. A member who signs in already is refused, and left as they were. With `--database-login token` it logs in there by a token in the place of a password, which it signs with the identity that the cloud gives its workload.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Three,
    examples: &[
        "org invite example --code code",
        "org invite example --code code --member ada@example.com",
    ],
    given: "and one id with `--code` and a new file for the code",
    form: Form {
        places: Places::These(&[Place::written("id", ID)]),
        flags: &[
            Flag::valued(CODE).required(),
            Flag::written("--member", ADDRESS),
            Flag::valued("--database").withheld(),
            DATABASE_LOGIN,
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The flag that names the new file.
const CODE: &str = "--code";

/// Answers `org invite` with what its form read of the words after its own: whom it invited, with what whoever ran it does with the file; or the refusal that says why it invited nobody.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<OrgInvited> {
    let &[id] = given.places.as_slice() else {
        return misread(&ORG_INVITE, &Unread::Places(given.places.len()));
    };
    let Some(file) = given.value(CODE) else {
        return misread(&ORG_INVITE, &Unread::Missing(CODE));
    };
    let Ok(organisation) = id.parse() else {
        return misread(&ORG_INVITE, &ID.unread("id"));
    };
    let member = given.value("--member").map(str::parse::<Email>);
    let Ok(member) = member.transpose() else {
        return misread(&ORG_INVITE, &ADDRESS.unread("--member"));
    };
    let inviting = Inviting {
        organisation,
        member,
        file: PathBuf::from(file),
    };
    answered(
        &ORG_INVITE,
        program.database,
        given,
        |database| program.operate.invite(database, &inviting),
        |invited| vec![handing(given, invited)],
    )
}

/// Returns what whoever ran `org invite` with `given` does once it `invited` a member: they hand the file on, and run the line again, with a new file in the place of that one, only where it is lost.
fn handing(given: &Given<'_>, invited: &OrgInvited) -> NextAction {
    let OrgInvited {
        organisation: _,
        member: _,
        address,
        file,
        ends,
    } = invited;
    let mut lost = given.clone();
    lost.named.remove(CODE);
    let again = ORG_INVITE.again(&lost);
    let mut params = again.params.unwrap_or_default();
    let new = Param {
        description: Some("A new file for the new code.".to_owned()),
        ..Param::default()
    };
    params.insert("file".to_owned(), new);
    NextAction {
        params: Some(params),
        ..NextAction::literal(
            &format!("{} {CODE} <file>", again.command),
            &format!(
                "Hand the file `{file}` to {address} by a way of your own: its code lets them sign in for the first time until {ends}; and run this line only where the file is lost, since it makes a new code and the one in that file is refused from then on."
            ),
        )
    }
}
