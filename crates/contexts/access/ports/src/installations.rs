// SPDX-License-Identifier: Apache-2.0
//! The part of the store's port that binds an installation (of an app) to its organisation: a consent, kept with its code as its member comes back with it, read under its lock, and ended once, by an outcome in the code's place; and the installation itself, bound to the store's organisation, or found bound already.

use std::fmt::{self, Debug, Formatter};
use std::future::Future;

use access_domain::ConsentOutcome;
use wire::Time;
use wire::access::ConsentId;
use wire::board::ActorId;

use crate::{Failure, Installation, Store};

/// The code (of a consent): what the outside service gives a browser that it sends back, which the program exchanges there once, to ask who the person is. Its `Debug` writes none of it, and it has no `Display`.
#[derive(Clone, PartialEq, Eq)]
pub struct ConsentCode(String);

impl ConsentCode {
    /// Reads a code from `text`, as the address of a return brings it, or as a store keeps it; none where `text` is empty.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| Self(text.to_owned()))
    }

    /// Returns it as it is written, for the service, and for the store that keeps it until then.
    #[must_use]
    pub fn written(&self) -> &str {
        &self.0
    }
}

impl Debug for ConsentCode {
    /// Writes the type, and never the code.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("ConsentCode(…)")
    }
}

/// A consent as its member brings it back, to be kept in the organisation of the store that is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewConsent {
    /// Its id, which its caller makes.
    pub id: ConsentId,
    /// The member who brings it back, whose right to bind is asked as it is bound.
    pub member: ActorId,
    /// The installation that it is of, as the return names it: that it is the person's, nothing has said yet.
    pub installation: Installation,
    /// Its code.
    pub code: ConsentCode,
}

/// A consent as the store keeps it: it waits, with its code, or it has ended, by an outcome, and then the store holds no code of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Consent {
    /// It has no outcome yet.
    Waiting {
        /// The member who brought it back.
        member: ActorId,
        /// The installation that it is of.
        installation: Installation,
        /// Its code.
        code: ConsentCode,
        /// When it was kept, by which its caller tells whether it is too old.
        kept: Time,
    },
    /// It has its outcome, which nothing changes.
    Ended {
        /// What came of it.
        outcome: ConsentOutcome,
        /// When.
        at: Time,
    },
}

/// The selection (of an installation): which of its account's repositories the service lets the app reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    /// Every one, those that the account makes later among them.
    All,
    /// Those that whoever gave the consent chose there.
    Chosen,
}

impl Selection {
    /// Returns the selection's word, which a store's row writes.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Chosen => "chosen",
        }
    }
}

/// What the service says of an installation as it is bound, kept for whoever reads which installations their organisation has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    /// The name of the account there that it is on, a person's or an organisation's, as the service writes it. The program finds nothing by it.
    pub account: String,
    /// Which of the account's repositories it reaches.
    pub selection: Selection,
}

/// What the store answers of the route (of an installation) that a unit asked it to keep. It names no organisation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// The installation had none: the unit has kept one to the store's organisation, and the installation with it.
    New,
    /// It belongs to the store's organisation already: the unit wrote nothing.
    Ours,
    /// It belongs to another organisation, whether or not that one was removed: the unit wrote nothing.
    Anothers,
}

/// What the binding of an installation needs of access's store: it keeps each consent of the organisation by its id, its code until the consent has an outcome and no longer, and each installation that is bound to the organisation; and it keeps the cell's route (of an installation), one for each installation at the most.
///
/// The two sides of it are two parts of the program's, each its own database role: [`Installations::keep_consent`] is the one call of whoever a person comes back to, who never reads a code again, and the rest are those of whoever asks the service, which keeps no consent. Each call takes a unit, and gives it back, as [`Store`]'s do: one that is not bound to the store's organisation is [`Failure::Misused`] of [`NOT_ITS_ORGANISATIONS`](crate::NOT_ITS_ORGANISATIONS), before it is asked what it has locked.
pub trait Installations: Store {
    /// Keeps `consent`, with its code, from the unit's time on.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where its member is no member of the organisation, or the store keeps a consent of its id already; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_consent(
        &self,
        unit: Self::Unit,
        consent: &NewConsent,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Locks the consent `id` until the unit ends, and returns it: of two units that lock one, the second waits, and reads what the first made of it. It is locked after the grants, where a unit locks both, and before the tokens. A unit that has locked it reads it again by the same call, whatever it has locked since.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has taken a lock that comes after a consent's and not this one; [`Failure::Corrupt`] where the organisation keeps no consent of the id, since whoever names one has it from what was kept beside it, or where its row does not read; [`Failure::Busy`] where another unit holds it for too long, or as anywhere; [`Failure::Lost`] as anywhere.
    fn lock_consent(
        &self,
        unit: Self::Unit,
        id: ConsentId,
    ) -> impl Future<Output = Result<(Self::Unit, Consent), Failure>> + Send;

    /// Binds the installation that the consent `id` is of to the store's organisation, where it belongs to none: keeps its route, and keeps it as `installed` says it is, bound by the consent's member at the unit's time. Or says that it belongs to one already, to this or to another, and never to which. Of two organisations that bind one at once, the second waits for the first's unit to end.
    ///
    /// It judges nobody, and leaves the consent as it waits: [`Installations::end_consent`], in the same unit, says what came of it.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the consent by [`Installations::lock_consent`]; [`Failure::Corrupt`] where the consent does not wait, or the account's name is empty; [`Failure::Busy`] where another unit binds the installation for too long, or as anywhere; [`Failure::Lost`] as anywhere.
    fn bind_installation(
        &self,
        unit: Self::Unit,
        id: ConsentId,
        installed: &Installed,
    ) -> impl Future<Output = Result<(Self::Unit, Route), Failure>> + Send;

    /// Ends the consent `id` by `outcome`, at the unit's time, and takes its code away in the same statement.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the consent by [`Installations::lock_consent`]; [`Failure::Corrupt`] where the consent does not wait, since an outcome is kept once; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn end_consent(
        &self,
        unit: Self::Unit,
        id: ConsentId,
        outcome: ConsentOutcome,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;
}
