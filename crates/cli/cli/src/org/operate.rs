// SPDX-License-Identifier: Apache-2.0
//! What the commands of organisations are answered with: the part that the host fills, an organisation as each command that makes one is asked to make it, a member as one is invited, an automation as one is made, and how their words are written.

use std::collections::BTreeMap;
use std::path::PathBuf;

use wire::access::{
    AutomationMade, Migrated, OrgCreated, OrgInvited, OrganisationId, Organisations,
};
use wire::object::Id;
use wire::policy::Email;

use crate::database::DatabaseGiven;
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

/// What `org create` keeps with the organisation that it makes, or not at all, where its line asks for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeptWith {
    /// The policy that follows the default: the text of each of its files, under the file's name, as `policy check` passes them, from the folder of `--policy`.
    pub policy: Option<BTreeMap<String, String>>,
    /// The first token of its first admin.
    pub first_token: Option<FirstToken>,
}

/// Where a first token goes that a line asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstToken {
    /// The new file that it is written to, from `--first-token`, readable by the user that it belongs to alone.
    pub file: PathBuf,
    /// The address of the server that it calls, from `--server`, written to the file beside it, as the client reads an address: one of TLS, `https://`, or one of plain HTTP at a loopback address, `http://`, with no `/` after it.
    pub server: String,
}

/// Why `org create` did not answer an organisation that it made, from a closed set.
#[derive(Debug)]
pub enum Uncreated {
    /// It made none: why, with what to do about it.
    Refused(Box<Refused>),
    /// The database went as the organisation was being kept, and the file that holds its first token is left, so that the same line is refused for that file: the refusal `answer_lost`. Whether it was made, `org list` says, which the command then offers first.
    Unknown(Box<Refused>),
}

impl From<Box<Refused>> for Uncreated {
    /// Returns `refused` as why none was made.
    fn from(refused: Box<Refused>) -> Self {
        Self::Refused(refused)
    }
}

/// Whom `org invite` is asked to invite, and where their code goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inviting {
    /// The organisation's id.
    pub organisation: OrganisationId,
    /// The address of the member, from `--member`; none for the organisation's first admin.
    pub member: Option<Email>,
    /// The new file that the code is written to, from `--code`, readable by the user that it belongs to alone.
    pub file: PathBuf,
}

/// The automation that `automation create` is asked to make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Automating {
    /// The id of its organisation.
    pub organisation: OrganisationId,
    /// Its own id, which the line chose.
    pub id: Id,
    /// Its first token.
    pub first_token: FirstToken,
}

/// The two database roles that `migrate` grants what each may do with the tables, by their names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Granted<'a> {
    /// The callers', as which the program runs the front.
    pub callers: &'a str,
    /// The platform's, as which the program runs the engine.
    pub platform: &'a str,
}

/// The part that the program hands the commands of organisations, which the host fills: it works on the whole of the database that `database` names, logged in to as it says, across its organisations.
pub trait Operate {
    /// Brings the database's tables to the program's shape, with what the database roles of `granted` may do with them, and then makes each organisation of `asked` that the database does not keep, in their order, each whole or not at all; and answers which it made, and which were kept already.
    ///
    /// # Errors
    ///
    /// Why it stopped, with what to do about it. What it did before stays done, and the same run again does the rest.
    fn migrate(
        &self,
        database: &DatabaseGiven,
        granted: Granted<'_>,
        asked: &[Asked],
    ) -> Result<Migrated, Box<Refused>>;

    /// Makes the organisation `asked`, whole, with what `with` says, and answers it with its first admin. A first token goes to its file alone.
    ///
    /// # Errors
    ///
    /// Why it did not, with what to do about it: `already_exists` where the database keeps the id already, that of an organisation removed among them, or keeps a policy under it and no organisation; and [`Uncreated::Unknown`], of `answer_lost`, where it is not known whether it did and the file of a first token is left.
    fn create(
        &self,
        database: &DatabaseGiven,
        asked: &Asked,
        with: &KeptWith,
    ) -> Result<OrgCreated, Uncreated>;

    /// Invites whom `inviting` says to sign in for the first time, by a code that it makes and writes to that new file alone, in place of any invitation that they held; and answers whom it invited, where the code is and when it ends.
    ///
    /// # Errors
    ///
    /// Why it did not, with what to do about it: they are bound to an identity already, nobody is found, or the file is there already, among others; or its answer was lost, so that it is not known whether it did. No file of its making is then left, but one that could not be removed, which the refusal names.
    fn invite(
        &self,
        database: &DatabaseGiven,
        inviting: &Inviting,
    ) -> Result<OrgInvited, Box<Refused>>;

    /// Makes the automation that `automating` says, with its token, which goes to its file alone; and answers it with its actor.
    ///
    /// # Errors
    ///
    /// Why it did not, with what to do about it: `no_organisation` where the database keeps no such organisation, or it was removed, `already_exists` where the organisation has an automation of the id, and `usage` where the file is there already, among others; or `answer_lost`, where it is not known whether it did, and the file is left.
    #[cfg(not(feature = "testing"))]
    fn automate(
        &self,
        database: &DatabaseGiven,
        automating: &Automating,
    ) -> Result<AutomationMade, Box<Refused>>;

    /// Makes an automation, as the host's own does; and where a test's stand-in, whose test makes none, says nothing of it, refuses with `bug`, under the feature `testing` alone.
    ///
    /// # Errors
    ///
    /// `bug`, where a stand-in says nothing of it.
    #[cfg(feature = "testing")]
    fn automate(&self, _: &DatabaseGiven, _: &Automating) -> Result<AutomationMade, Box<Refused>> {
        Err(Refused::bug("No automation is made by this stand-in."))
    }

    /// Answers the organisations that the database keeps whose ids come after `after`, or from the first where it is absent, and writes nothing.
    ///
    /// # Errors
    ///
    /// Why it did not, with what to do about it.
    fn list(
        &self,
        database: &DatabaseGiven,
        after: Option<&OrganisationId>,
    ) -> Result<Organisations, Box<Refused>>;
}

/// An organisation's id, as a word of a line.
pub(crate) const ID: Written = Written {
    how: "[a-z][a-z0-9-]{1,38}",
    reads: |word| word.parse::<OrganisationId>().is_ok(),
    found: None,
};

/// A person's address, as a word of a line.
pub(super) const ADDRESS: Written = Written {
    how: "name@example.com",
    reads: |word| word.parse::<Email>().is_ok(),
    found: None,
};

/// A server's address, as a word of a line, which the client reads as it reads the address that it calls.
pub(crate) const SERVER: Written = Written {
    how: "https://<host>[:<port>] or http://<loopback address>:<port>",
    reads: |word| client::address(word).is_some(),
    found: None,
};
