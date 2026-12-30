// SPDX-License-Identifier: Apache-2.0
//! The database that a command opens, as the program's environment names it and the program's one reader of an address reads it.

use std::ffi::OsString;

use cli::{AddressRead, Addresses, Refused};
use pg::{Address, Bound, Database};
use wire::access::OrganisationId;

use crate::refusals::unopened;

/// The id of the organisation that `up` makes: the one whose rows a release before this one kept, as access names it.
const LOCAL: &str = access_infrastructure::LOCAL;

/// Returns the id of the organisation that `up` makes, [`LOCAL`].
///
/// # Errors
///
/// `bug` where [`LOCAL`] does not read as an organisation's id, which no caller meets.
pub(crate) fn local_id() -> Result<OrganisationId, Box<Refused>> {
    LOCAL.parse().map_err(|refusal: wire::Refusal| {
        Refused::bug(&format!(
            "The id of the organisation that `up` makes, `{LOCAL}`, does not read: {refusal}"
        ))
    })
}

/// Returns `database` bound to the organisation that `up` makes, [`LOCAL`], as access binds a database to an organisation: what access's, the board's and the flow's stores are built from.
///
/// # Errors
///
/// `bug` where [`LOCAL`] does not read as an organisation's id, which no caller meets.
pub(crate) fn local(database: &Database) -> Result<Bound, Box<Refused>> {
    Ok(access_infrastructure::bound(database.clone(), &local_id()?))
}

/// Opens for `command` the database whose address is `text`, as the command line hands it on, and returns it with that address. It is the one way that a command opens the database that its line or the environment names; `up`, which makes a database ready, opens its own.
///
/// # Errors
///
/// What [`address`] refuses, and what [`unopened`] reads of a failure to open the database.
pub(crate) async fn open(text: &str, command: &str) -> Result<(Address, Database), Box<Refused>> {
    let address = address(text)?;
    let database = Database::open(&address)
        .await
        .map_err(|failure| unopened(&failure, &address, command))?;
    Ok((address, database))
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
