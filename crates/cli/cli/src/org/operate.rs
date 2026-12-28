// SPDX-License-Identifier: Apache-2.0
//! What `migrate`, `org create` and `org list` are answered with: the part that the host fills, an organisation as each is asked to make it, and how the words of the three are written.

use wire::access::{Migrated, OrgCreated, OrganisationId, Organisations};
use wire::policy::Email;

use crate::refused::Refused;
use crate::words::Written;

/// An organisation to make: its id, and the address of its first admin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// Its id.
    pub id: OrganisationId,
    /// The email address of its first admin.
    pub admin: Email,
}

/// The two database roles that `migrate` grants what each may do with the tables, by their names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Granted<'a> {
    /// The callers', as which the front is designed to run.
    pub callers: &'a str,
    /// The platform's, as which the engine is designed to run.
    pub platform: &'a str,
}

/// The part that the program hands `migrate`, `org create` and `org list`, which the host fills: it works on the whole of the database whose address is `database`, which the program's reader read, across its organisations.
pub trait Operate {
    /// Brings the database's tables to the program's shape, with what the database roles of `granted` may do with them, and then makes each organisation of `asked` that the database does not keep, in their order, each whole or not at all; and answers which it made, and which were kept already.
    ///
    /// # Errors
    ///
    /// Why it stopped, with what to do about it. What it did before stays done, and the same run again does the rest.
    fn migrate(
        &self,
        database: &str,
        granted: Granted<'_>,
        asked: &[Asked],
    ) -> Result<Migrated, Box<Refused>>;

    /// Makes the organisation `asked`, whole, and answers it with its first admin.
    ///
    /// # Errors
    ///
    /// Why it did not, with what to do about it: `already_exists` where the database keeps the id already, that of an organisation removed among them, or keeps a policy under it and no organisation.
    fn create(&self, database: &str, asked: &Asked) -> Result<OrgCreated, Box<Refused>>;

    /// Answers the organisations that the database keeps whose ids come after `after`, or from the first where it is absent, and writes nothing.
    ///
    /// # Errors
    ///
    /// Why it did not, with what to do about it.
    fn list(
        &self,
        database: &str,
        after: Option<&OrganisationId>,
    ) -> Result<Organisations, Box<Refused>>;
}

/// An organisation's id, as a word of a line.
pub(super) const ID: Written = Written {
    as_written: "[a-z][a-z0-9-]{1,38}",
    reads: |word| word.parse::<OrganisationId>().is_ok(),
};

/// A person's address, as a word of a line.
pub(super) const ADDRESS: Written = Written {
    as_written: "name@example.com",
    reads: |word| address(word).is_some(),
};

/// Returns the email address that `text` writes: something, one `@` and something, with no space; none where it writes none. It is what the chart's schema holds an admin's address to.
pub(super) fn address(text: &str) -> Option<Email> {
    let (name, place) = text.split_once('@')?;
    let whole = !name.is_empty() && !place.is_empty() && !place.contains('@');
    let read = whole && !text.contains(char::is_whitespace);
    read.then(|| text.parse().ok()).flatten()
}
