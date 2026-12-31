// SPDX-License-Identifier: Apache-2.0
//! The part of the store's port that makes an automation: the one call that keeps an automation by its id, with its actor, or says why it kept none.

use std::future::Future;

use wire::board::ActorId;
use wire::object::Id;

use crate::{Failure, Store};

/// What the making of an automation needs of access's store: it keeps each automation of the organisation by its id, with the actor that it is, and gives no id twice.
///
/// Its call takes a unit, and gives it back, as [`Store`]'s do: one that is not bound to the store's organisation is [`Failure::Misused`] of [`NOT_ITS_ORGANISATIONS`](crate::NOT_ITS_ORGANISATIONS), before it is asked what it has locked.
pub trait Automations: Store {
    /// Keeps the automation `id`, and `actor`, which the store does not keep yet, as the actor that it is, where the organisation is there and keeps no automation of the id; and says which it was, the organisation judged first. It asks under the organisation's tokens' lock, so that of two units that ask for one id at once the second finds what the first kept, and so that the automation's token is kept in the same unit.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the tokens by [`Store::lock_tokens`]; [`Failure::Corrupt`] where the store keeps `actor` already; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn automation(
        &self,
        unit: Self::Unit,
        id: &Id,
        actor: ActorId,
    ) -> impl Future<Output = Result<(Self::Unit, Automation), Failure>> + Send;
}

/// What the store keeps of an automation that a unit asked it to keep, as [`Automations::automation`] answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Automation {
    /// It kept none of the id, and the unit has kept it, with its actor.
    New,
    /// It keeps one of the id already: the unit wrote nothing.
    Kept,
    /// The organisation is not there, or was removed: the unit wrote nothing.
    NoOrganisation,
}
