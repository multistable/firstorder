// SPDX-License-Identifier: Apache-2.0
//! The database that a command opens, as the program's environment names it and the program's one reader of an address reads it, and the one way that it is opened, logged in to as the command's line says: by a password, or, as [`login`] does, by a token.

mod login;

use std::ffi::OsString;
use std::sync::Arc;

use cli::{AddressRead, Addresses, DatabaseGiven, DatabaseLogin, Refused};
use jiff::Timestamp;
use pg::{Address, Bound, Database};
use wire::access::OrganisationId;

pub(crate) use login::{Identity, REGION_VARIABLES, Workload};

use self::login::unasked;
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

/// What the program opens a command's database with, as its environment and its composition gave it.
pub(crate) struct Opener {
    /// The value of each of [`REGION_VARIABLES`], in their order, where it is set.
    pub(crate) regions: [Option<OsString>; 2],
    /// The program's clock, at which a token is signed.
    pub(crate) clock: fn() -> Timestamp,
    /// Who gives the credentials that a token is signed with.
    pub(crate) identity: Arc<dyn Identity>,
}

impl Opener {
    /// Opens for `command` the database that `given` names, logged in to as it says, and returns it with its address. It is the one way that a command opens the database that its line or the environment names; `up`, which makes a database ready, opens its own.
    ///
    /// # Errors
    ///
    /// What [`address`] refuses, what [`unopened`] reads of a failure to open the database, and, for a login by a token, what [`Opener::source`] refuses and [`unasked`] reads. Where that login is refused for what the program, the environment or the workload lacks, the server was asked nothing.
    pub(crate) async fn open(
        &self,
        given: &DatabaseGiven,
        command: &str,
    ) -> Result<(Address, Database), Box<Refused>> {
        let address = address(&given.address)?;
        let database = match given.login {
            DatabaseLogin::Password => Database::open(&address)
                .await
                .map_err(|failure| unopened(&failure, &address, command))?,
            DatabaseLogin::Token => {
                let source = self.source(&address, command)?;
                Database::open_asking(&address, source)
                    .await
                    .map_err(|why| unasked(why, &address, command))?
            }
        };
        Ok((address, database))
    }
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

/// Where the program's environment names the database and gives a password of it, and the program's reader of a database's address.
pub(crate) struct Reader {
    /// The value of `FIRSTORDER_DATABASE`, where it is set.
    pub(crate) variable: Option<OsString>,
    /// The value of `PGPASSWORD`, which gives a password beside an address, where it is set: a secret, which is asked only whether it is there.
    pub(crate) beside: Option<OsString>,
}

impl Addresses for Reader {
    fn variable(&self) -> Option<OsString> {
        self.variable.clone()
    }

    fn gives_password(&self) -> bool {
        self.beside.as_ref().is_some_and(|held| !held.is_empty())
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
pub(crate) mod tests;
