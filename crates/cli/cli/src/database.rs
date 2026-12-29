// SPDX-License-Identifier: Apache-2.0
//! The database that a command opens: its address, read from `--database` or from `FIRSTORDER_DATABASE` as every such command reads it, and the answer of a command that does one thing on it.

use std::ffi::OsString;

use wire::{Envelope, NextAction};

use crate::commands::Command;
use crate::refused::Refused;
use crate::words::Given;

/// The variable of the program's environment that names the database that a command opens, where `--database` does not.
pub const DATABASE_VARIABLE: &str = "FIRSTORDER_DATABASE";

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

    /// Reads `text` as a database's address, as the program reads the one that a command opens, and answers what it finds.
    fn read(&self, text: &str) -> AddressRead;
}

/// Returns what to do about a database that `FIRSTORDER_DATABASE` does not name as it is to be named.
fn naming() -> String {
    format!(
        "Name the database in `{DATABASE_VARIABLE}`, as `postgresql://<user>:<password>@<host>:<port>/<database>`, or give `--database` its address with no password, which `PGPASSWORD` or a `.pgpass` file then gives."
    )
}

/// Returns the text of the database's address, as [`named`] does, for a command that opens no database but one that is named.
///
/// # Errors
///
/// `usage` where neither names one, and what [`named`] refuses.
pub(crate) fn database(
    given: Option<&str>,
    reader: &dyn Addresses,
) -> Result<String, Box<Refused>> {
    named(given, reader)?.ok_or_else(|| {
        Refused::usage(
            &format!(
                "No database is named: `--database` gives none, and `{DATABASE_VARIABLE}` is not set."
            ),
            &naming(),
        )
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

/// Returns the answer of `command`, whose form takes `--database`, to a line that gave `given`: what `done` answers on the database that the line or the variable names, as `reader` reads it, or the refusal that says why not, with the line to run again; after an answer, `next` says what can be run next. A line whose address is wrong is refused before `done` is called.
pub(crate) fn answered<R>(
    command: &Command,
    reader: &dyn Addresses,
    given: &Given<'_>,
    done: impl FnOnce(&str) -> Result<R, Box<Refused>>,
    next: impl FnOnce(&R) -> Vec<NextAction>,
) -> Envelope<R> {
    let result = database(given.value("--database"), reader).and_then(|database| done(&database));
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
