// SPDX-License-Identifier: Apache-2.0
//! The database that a command opens: its address, read from `--database` or from `FIRSTORDER_DATABASE` as every such command reads it.

use std::ffi::OsString;

use crate::refused::Refused;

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

/// Returns the text of the database's address that `--database` gives, else the one that `FIRSTORDER_DATABASE` holds, as each command that opens a database gives it, once the program's reader, which `reader` holds, reads it as an address; an argument that holds a password is refused too, since every user of the machine sees a program's arguments.
pub(crate) fn database(
    given: Option<&str>,
    reader: &dyn Addresses,
) -> Result<String, Box<Refused>> {
    let usage = Refused::usage;
    let named = format!(
        "Name the database in `{DATABASE_VARIABLE}`, as `postgresql://<user>:<password>@<host>:<port>/<database>`, or give `--database` its address with no password, which `PGPASSWORD` or a `.pgpass` file then gives."
    );
    if let Some(given) = given {
        return match reader.read(given) {
            AddressRead::Address => Ok(given.to_owned()),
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
        return Err(usage(
            &format!(
                "No database is named: `--database` gives none, and `{DATABASE_VARIABLE}` is not set."
            ),
            &named,
        ));
    };
    let text = variable.into_string().map_err(|_| {
        usage(
            &format!("`{DATABASE_VARIABLE}` is no UTF-8 text, and an address of a database is."),
            &named,
        )
    })?;
    match reader.read(&text) {
        AddressRead::Address | AddressRead::Password => Ok(text),
        AddressRead::Unread { why, fix } => Err(usage(
            &format!("The address that `{DATABASE_VARIABLE}` holds does not read. {why}"),
            fix.as_deref().unwrap_or(&named),
        )),
    }
}
