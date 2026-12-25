// SPDX-License-Identifier: Apache-2.0
//! The database that a command opens, as the program's environment names it and the program's one reader of an address reads it.

use std::ffi::OsString;

use cli::{AddressRead, Addresses, Refused};
use pg::{Address, Bound, Database, Key};
use wire::access::OrganisationId;

/// The id of the one organisation that the program serves, until each of its endpoints names one: the one whose rows a release before this one kept, as access names it.
const LOCAL: &str = access_infrastructure::LOCAL;

/// Returns the id of the one organisation that the program serves, [`LOCAL`]: the organisation that `serve` makes as it starts.
///
/// # Errors
///
/// `bug` where [`LOCAL`] does not read as an organisation's id, which no caller meets.
pub(crate) fn local_id() -> Result<OrganisationId, Box<Refused>> {
    LOCAL.parse().map_err(|refusal: wire::Refusal| {
        Refused::bug(&format!(
            "The one organisation's id, `{LOCAL}`, does not read: {refusal}"
        ))
    })
}

/// Returns `database` bound to the one organisation that the program serves, by its id, [`LOCAL`], as its key: what the board's and the flow's stores are built from.
///
/// # Errors
///
/// `bug` where [`LOCAL`] does not read as an organisation's id, or the id as a key, which no caller meets.
pub(crate) fn local(database: &Database) -> Result<Bound, Box<Refused>> {
    let id = local_id()?;
    let key = Key::read(id.as_str()).map_err(|unread| {
        Refused::bug(&format!(
            "The one organisation's id, `{id}`, is no key: {unread}"
        ))
    })?;
    Ok(Bound::new(database.clone(), key))
}

/// Returns the address of `text`, which this reader read as one before the command was answered, as the command line hands it on: the same reader reads it to the same address, so a text that does not read here is a `bug`, and no caller meets it.
///
/// # Errors
///
/// `bug` where `text` does not read as an address.
pub(crate) fn address(text: &str) -> Result<Address, Box<Refused>> {
    Address::read(text).map_err(|unread| {
        Refused::bug(&format!(
            "The database's address, which the program's reader read, does not read again: {unread}"
        ))
    })
}

/// Where the program's environment names the database, and the program's reader of a database's address.
pub(crate) struct Reader {
    /// The value of `FIRSTORDER_DATABASE`, where it is set.
    pub(crate) variable: Option<OsString>,
}

impl Addresses for Reader {
    fn variable(&self) -> Option<OsString> {
        self.variable.clone()
    }

    fn read(&self, text: &str) -> AddressRead {
        match Address::read(text) {
            Ok(address) if address.holds_password() => AddressRead::Password,
            Ok(_) => AddressRead::Address,
            Err(unread) => AddressRead::Unread {
                why: unread.to_string(),
                fix: unread.fix().map(str::to_owned),
            },
        }
    }
}

#[cfg(test)]
mod tests;
