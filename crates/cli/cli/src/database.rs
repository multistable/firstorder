// SPDX-License-Identifier: Apache-2.0
//! The database that a command opens: its address, read from `--database` or from `FIRSTORDER_DATABASE` as every such command reads it, how the command logs in there, read from `--database-login`, and the answer of a command that does one thing on it.

use std::ffi::OsString;

use serde_json::Value;
use wire::{Envelope, NextAction};

use crate::commands::Command;
use crate::refused::Refused;
use crate::words::{Choice, Flag, Given};

/// The variable of the program's environment that names the database that a command opens, where `--database` does not.
pub const DATABASE_VARIABLE: &str = "FIRSTORDER_DATABASE";

/// The variable of the program's environment that gives the password of a database whose address holds none, as the driver reads it.
pub const PASSWORD_VARIABLE: &str = "PGPASSWORD";

/// The login by a token, as `--database-login` names it.
const TOKEN: &str = "token";

/// The logins that `--database-login` names. The one by a password is that of a line that leaves the flag out, so it is none of them.
const LOGINS: Choice = Choice {
    valid: || vec![TOKEN.to_owned()],
};

/// The flag that says how a command logs in to its database where it is by no password, which every command that opens the database that it is given takes. `up` takes none: it logs in there as three roles, two of which it makes with the address's password.
pub(crate) const DATABASE_LOGIN: Flag = Flag::one_of("--database-login", LOGINS);

/// How a command logs in to its database.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatabaseLogin {
    /// By the password that the address holds, or that `PGPASSWORD` or a `.pgpass` file gives, or by none.
    Password,
    /// By a token in the place of a password, which the program signs with the identity that the cloud gives its workload, and signs again for as long as it runs.
    Token,
}

/// The database that a command is given, and how it logs in there. It is never printed, since its address may hold a password.
#[derive(Clone)]
pub struct DatabaseGiven {
    /// The text of the database's address, from `--database` or from `FIRSTORDER_DATABASE`, which the program's reader read as an address, and which no line writes.
    pub address: String,
    /// How the command logs in there, from `--database-login`.
    pub login: DatabaseLogin,
}

/// What the program's reader of a database's address finds in a text, as [`Addresses::read`] answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddressRead {
    /// An address that holds no password.
    Address,
    /// An address that holds a password, as the driver reads one.
    Password,
    /// No address of the forms that the reader takes, which holds nothing of the text.
    Unread {
        /// Why, in the reader's sentence.
        why: String,
        /// What to do about it, where the reader knows better than this module's fix for an address that does not read, as where TLS is asked for.
        fix: Option<String>,
    },
}

/// The part that the program hands each command that opens a database, which the host fills and hands to [`run`](crate::run): where the program's environment names the database, and the program's one reader of a database's address.
pub trait Addresses {
    /// Returns the value of `FIRSTORDER_DATABASE` in the program's environment; none where it is not set.
    fn variable(&self) -> Option<OsString>;

    /// Returns whether the program's environment gives a password in `PGPASSWORD`. An empty one is none.
    fn gives_password(&self) -> bool;

    /// Reads `text` as a database's address, as the program reads the one that a command opens, and answers what it finds.
    fn read(&self, text: &str) -> AddressRead;
}

/// Returns what to do about a database that `FIRSTORDER_DATABASE` does not name as it is to be named.
fn naming() -> String {
    format!(
        "Name the database in `{DATABASE_VARIABLE}`, as `postgresql://<user>:<password>@<host>:<port>/<database>`, or give `--database` its address with no password, which `PGPASSWORD` or a `.pgpass` file then gives."
    )
}

/// Returns the database that `given`, or else the variable, names, as [`named`] reads its address, and how the line says to log in there, for a command that opens no database but one that is named.
///
/// # Errors
///
/// `usage` where neither names one, and what [`named`] and [`by_token_alone`] refuse; `bug` where the line names a login that its form does not take, which the reader of words refused before.
pub(crate) fn database(
    given: &Given<'_>,
    reader: &dyn Addresses,
) -> Result<DatabaseGiven, Box<Refused>> {
    let address = named(given.value("--database"), reader)?.ok_or_else(|| {
        Refused::usage(
            &format!(
                "No database is named: `--database` gives none, and `{DATABASE_VARIABLE}` is not set."
            ),
            &naming(),
        )
    })?;
    let login = match given.value(DATABASE_LOGIN.name) {
        None => DatabaseLogin::Password,
        Some(TOKEN) => {
            by_token_alone(&address, reader)?;
            DatabaseLogin::Token
        }
        Some(_) => {
            return Err(Refused::bug(
                "The line names a login to its database that its form does not take, and its form took it.",
            ));
        }
    };
    Ok(DatabaseGiven { address, login })
}

/// Refuses a login by a token to the database at `address` where a password is given beside it, by the address or by `PGPASSWORD`: which of the two is meant is not known, and a password that nothing uses is a secret that is kept for nothing. One that a `.pgpass` file gives is passed over, and nothing says so, since the driver alone reads that file. An argument's address holds none by now, since [`named`] refuses one that does, so an address that holds one is the variable's.
///
/// # Errors
///
/// `usage`, which names what gives the password, and nothing of it.
fn by_token_alone(address: &str, reader: &dyn Addresses) -> Result<(), Box<Refused>> {
    let held = match reader.read(address) {
        AddressRead::Password => true,
        AddressRead::Address | AddressRead::Unread { why: _, fix: _ } => false,
    };
    let (gives, mend) = if held {
        (
            format!("the address that `{DATABASE_VARIABLE}` holds"),
            format!("Take the password out of the address in `{DATABASE_VARIABLE}`"),
        )
    } else if reader.gives_password() {
        (
            format!("`{PASSWORD_VARIABLE}`"),
            format!("Unset `{PASSWORD_VARIABLE}`"),
        )
    } else {
        return Ok(());
    };
    let refused = Refused::usage(
        &format!(
            "This line logs in to its database by a token, as `{} {TOKEN}` says, and {gives} gives a password beside it.",
            DATABASE_LOGIN.name
        ),
        &format!(
            "{mend}, or leave `{}` out to log in by that password.",
            DATABASE_LOGIN.name
        ),
    );
    Err(refused.told([("argument", Value::from(DATABASE_LOGIN.name))]))
}

/// Returns what `given` says of its database alone, its address and the login there, so that the line of another command that is offered after it opens the same database in the same way.
pub(crate) fn same_database<'a>(given: &Given<'a>) -> Given<'a> {
    ["--database", DATABASE_LOGIN.name]
        .into_iter()
        .filter_map(|flag| Some((flag, given.value(flag)?)))
        .fold(Given::default(), |same, (flag, value)| {
            same.with(flag, value)
        })
}

/// Returns the text of the database's address that `--database` gives, else the one that `FIRSTORDER_DATABASE` holds, as each command that opens a database gives it, once the program's reader, which `reader` holds, reads it as an address; and none where neither names one, an empty variable being read as one that is not set.
///
/// # Errors
///
/// `usage` where what names it is no address, and where an argument holds a password, since every user of the machine sees a program's arguments.
pub(crate) fn named(
    given: Option<&str>,
    reader: &dyn Addresses,
) -> Result<Option<String>, Box<Refused>> {
    let usage = Refused::usage;
    if let Some(given) = given {
        return match reader.read(given) {
            AddressRead::Address => Ok(Some(given.to_owned())),
            AddressRead::Password => Err(usage(
                "The address that `--database` gives holds a password, which an argument shows to every user of the machine.",
                &format!(
                    "Name the database in `{DATABASE_VARIABLE}` in its place, or give `--database` its address with no password, which `PGPASSWORD` or a `.pgpass` file then gives."
                ),
            )),
            AddressRead::Unread { why, fix } => Err(usage(
                &format!("The address that `--database` gives does not read. {why}"),
                fix.as_deref().unwrap_or(
                    "Give `--database` the database's address, as `postgresql://<user>@<host>:<port>/<database>`.",
                ),
            )),
        };
    }
    let Some(variable) = reader.variable().filter(|variable| !variable.is_empty()) else {
        return Ok(None);
    };
    let text = variable.into_string().map_err(|_| {
        usage(
            &format!("`{DATABASE_VARIABLE}` is no UTF-8 text, and an address of a database is."),
            &naming(),
        )
    })?;
    match reader.read(&text) {
        AddressRead::Address | AddressRead::Password => Ok(Some(text)),
        AddressRead::Unread { why, fix } => Err(usage(
            &format!("The address that `{DATABASE_VARIABLE}` holds does not read. {why}"),
            &fix.unwrap_or_else(naming),
        )),
    }
}

/// Returns the answer of `command`, whose form takes `--database` and `--database-login`, to a line that gave `given`: what `done` answers on the database that the line or the variable names, as [`database`] reads it by `reader`, or the refusal that says why not, with the line to run again; after an answer, `next` says what can be run next. A line whose address or login is wrong is refused before `done` is called.
pub(crate) fn answered<R>(
    command: &Command,
    reader: &dyn Addresses,
    given: &Given<'_>,
    done: impl FnOnce(&DatabaseGiven) -> Result<R, Box<Refused>>,
    next: impl FnOnce(&R) -> Vec<NextAction>,
) -> Envelope<R> {
    let result = database(given, reader).and_then(|database| done(&database));
    ended(command, given, result, next)
}

/// Returns the answer of `command` to a line that gave `given`, once it ended with `result`: what it did, and what `next` says can be run next; or the refusal, with the line to run again.
pub(crate) fn ended<R>(
    command: &Command,
    given: &Given<'_>,
    result: Result<R, Box<Refused>>,
    next: impl FnOnce(&R) -> Vec<NextAction>,
) -> Envelope<R> {
    let args = command.args(given);
    match result {
        Ok(result) => {
            let next = next(&result);
            Envelope::answered(&command.line(), result, next).with_args(args)
        }
        Err(refused) => refused.envelope(command, args, Some(command.again(given))),
    }
}

#[cfg(test)]
mod tests;
