// SPDX-License-Identifier: Apache-2.0
//! The engine's use cases as two values, which the engine's loop calls each beat: [`Engine`], the whole cell's, which holds the lease, renews it and gives it back, reads where an engine has a place and which organisations have work, and gives the value of one of them; and [`InOrganisation`], that one's, on whose stores alone the engine looks for what no engine signed, takes, follows, advances and performs. Neither holds a policy: each advance reads the one in force. Beside them stands the one function by which each of these use cases fences a unit for the engine's lease.

use std::future::Future;
use std::num::NonZeroU16;
use std::sync::Arc;

use access_application::Installations;
use board_application::{ArrivalNumber, Inbox};
use flow_domain::{EffectId, KeptEffect, Lease, LeaseNumber};
use flow_ports::{Attempts, Effects};
use landing_application::{AppExchange, Landing};
use wire::Time;
use wire::access::{OrganisationId, Signatures};
use wire::board::{ActorId, CardId};

use crate::{
    Advanced, Failing, Failure, Following, Looking, Performed, Rest, Taking, advance, cards_due,
    effects_due, follow_once, give_back_lease, hold_lease, keep_failure, keep_untaken,
    keep_untried, make_unsigned_due, organisations_followed, organisations_with_work, perform,
    renew_lease, take_once,
};

/// Fences `unit` for the lease numbered `lease`, by the flow's store, and returns it, or none where the lease is another's, since an engine claimed a later one: each use case that writes then says so in an answer of its own, and keeps nothing.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails for any other reason.
pub(crate) async fn fenced<F: flow_ports::Store>(
    flow: &F,
    unit: F::Unit,
    lease: LeaseNumber,
) -> Result<Option<F::Unit>, Failure> {
    match flow.fence(unit, lease).await {
        Ok(unit) => Ok(Some(unit)),
        Err(flow_ports::Failure::Superseded) => Ok(None),
        Err(failure) => Err(Failure::Flow(failure)),
    }
}

/// The engine's use cases of the whole cell, as one value that holds what they run on: the loop calls it, and knows no store. What the engine does in an organisation goes through the value that [`Engine::in_organisation`] gives of that one, so that no call mixes two organisations' stores.
pub trait Engine: Send + Sync {
    /// The engine's use cases in one organisation.
    type Within: InOrganisation;

    /// Holds the engine's lease, as [`hold_lease`](crate::hold_lease) does: renews `mine`, the number of its lease with how many of its beats have failed, one after another, where the lease still stands, or claims one where the last ran out. None where another engine's lease stands.
    ///
    /// # Errors
    ///
    /// As [`hold_lease`](crate::hold_lease) fails.
    fn hold(
        &self,
        mine: Option<(LeaseNumber, u32)>,
    ) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send;

    /// Renews the engine's lease numbered `lease`, as [`renew_lease`](crate::renew_lease) does, with `failed_beats`, how many of the engine's beats have failed, one after another, and claims none. None where it no longer stands.
    ///
    /// # Errors
    ///
    /// As [`renew_lease`](crate::renew_lease) fails.
    fn renew(
        &self,
        lease: LeaseNumber,
        failed_beats: u32,
    ) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send;

    /// Gives back the engine's lease numbered `lease`, as [`give_back_lease`](crate::give_back_lease) does.
    ///
    /// # Errors
    ///
    /// As [`give_back_lease`](crate::give_back_lease) fails.
    fn give_back(&self, lease: LeaseNumber) -> impl Future<Output = Result<(), Failure>> + Send;

    /// Returns each organisation of the cell where an engine has a place, once, by ascending id, as [`organisations_followed`](crate::organisations_followed) does.
    ///
    /// # Errors
    ///
    /// As [`organisations_followed`](crate::organisations_followed) fails.
    fn organisations_followed(
        &self,
    ) -> impl Future<Output = Result<Vec<OrganisationId>, Failure>> + Send;

    /// Returns each organisation of the cell that has work, once, by ascending id, with the forge resting until `rest`, where it rests, as [`organisations_with_work`](crate::organisations_with_work) does.
    ///
    /// # Errors
    ///
    /// As [`organisations_with_work`](crate::organisations_with_work) fails.
    fn organisations_with_work(
        &self,
        rest: Option<Time>,
    ) -> impl Future<Output = Result<Vec<OrganisationId>, Failure>> + Send;

    /// Returns the engine's use cases in `organisation`, as [`Organisations::parts`] gives them.
    ///
    /// # Errors
    ///
    /// As [`Organisations::parts`] fails.
    fn in_organisation(
        &self,
        organisation: &OrganisationId,
    ) -> impl Future<Output = Result<Self::Within, Failure>> + Send;
}

/// The engine's use cases in one organisation, as one value that holds what they run on, that organisation's alone.
pub trait InOrganisation: Send + Sync {
    /// Looks, for the lease numbered `lease`, for the organisation's offers (of an attempt) that no engine signed, and makes the card of each due, as [`make_unsigned_due`](crate::make_unsigned_due) does.
    ///
    /// # Errors
    ///
    /// As [`make_unsigned_due`](crate::make_unsigned_due) fails.
    fn make_unsigned_due(
        &self,
        lease: LeaseNumber,
    ) -> impl Future<Output = Result<Looking, Failure>> + Send;

    /// Takes the organisation's next arrival for the lease numbered `lease`, as [`take_once`](crate::take_once) does.
    ///
    /// # Errors
    ///
    /// As [`take_once`](crate::take_once) fails.
    fn take(&self, lease: LeaseNumber) -> impl Future<Output = Result<Taking, Failure>> + Send;

    /// Keeps, for the lease numbered `lease`, that the taking of the organisation's next arrival failed for what no later try mends by itself, as [`keep_untaken`](crate::keep_untaken) does, and returns the arrival where that set it aside.
    ///
    /// # Errors
    ///
    /// As [`keep_untaken`](crate::keep_untaken) fails.
    fn keep_untaken(
        &self,
        lease: LeaseNumber,
    ) -> impl Future<Output = Result<Option<ArrivalNumber>, Failure>> + Send;

    /// Follows the organisation's log once for the lease numbered `lease`, at most `limit` lines, as [`follow_once`](crate::follow_once) does.
    ///
    /// # Errors
    ///
    /// As [`follow_once`](crate::follow_once) fails.
    fn follow(
        &self,
        lease: LeaseNumber,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<Following, Failure>> + Send;

    /// Returns at most `limit` of the organisation's cards that are due by the store's time now, the earliest due first, as [`cards_due`] does.
    ///
    /// # Errors
    ///
    /// As [`cards_due`] fails.
    fn due(&self, limit: NonZeroU16) -> impl Future<Output = Result<Vec<CardId>, Failure>> + Send;

    /// Advances `card` for the lease numbered `lease`, as [`advance`](crate::advance) does, under the organisation's policy in force.
    ///
    /// # Errors
    ///
    /// As [`advance`](crate::advance) fails.
    fn advance(
        &self,
        lease: LeaseNumber,
        card: CardId,
    ) -> impl Future<Output = Result<Advanced, Failure>> + Send;

    /// Returns at most `limit` of the organisation's effects that are due by the store's time now, the earliest due first, but for those that wait while the forge rests until `rest`, as [`effects_due`] does.
    ///
    /// # Errors
    ///
    /// As [`effects_due`] fails.
    fn owed(
        &self,
        limit: NonZeroU16,
        rest: Option<Time>,
    ) -> impl Future<Output = Result<Vec<KeptEffect>, Failure>> + Send;

    /// Performs the effect of the row `effect`, for no lease, and writes in `rest` the forge's rest that its try began, as [`perform`](crate::perform) does.
    ///
    /// # Errors
    ///
    /// As [`perform`](crate::perform) fails.
    fn perform(
        &self,
        effect: EffectId,
        rest: &mut Option<Rest>,
    ) -> impl Future<Output = Result<Performed, Failure>> + Send;

    /// Keeps, for no lease, that performing the effect of the row `effect` failed before a try of it began, as [`keep_untried`] does.
    ///
    /// # Errors
    ///
    /// As [`keep_untried`] fails.
    fn keep_untried(&self, effect: EffectId) -> impl Future<Output = Result<(), Failure>> + Send;

    /// Keeps, for the lease numbered `lease`, that the advance of `card` failed, as [`keep_failure`] does.
    ///
    /// # Errors
    ///
    /// As [`keep_failure`] fails.
    fn keep_failure(
        &self,
        lease: LeaseNumber,
        card: CardId,
    ) -> impl Future<Output = Result<Failing, Failure>> + Send;
}

/// What gives the engine's parts in one organisation. The program fills it, since it alone names each context's store and binds them to one organisation.
pub trait Organisations: Send + Sync {
    /// The engine's parts in one organisation.
    type Parts: InOrganisation;

    /// Returns the engine's parts in `organisation`: its stores, each bound to it, and its platform's actor, which is read here, once for the value.
    ///
    /// # Errors
    ///
    /// [`Failure::Board`] where the platform's actor is not read or kept, and [`Failure::NoActor`] where no id is given for one that is not kept yet.
    fn parts(
        &self,
        organisation: &OrganisationId,
    ) -> impl Future<Output = Result<Self::Parts, Failure>> + Send;
}

/// The engine's parts in the whole cell: the cell's side of the board's store and of the flow's, each bound to no organisation, and what gives its parts in one organisation. It is the value that the program hands its loop.
pub struct CellParts<B, F, O> {
    /// The cell's side of the board's store, which reads every organisation's head and its newest arrival's number.
    pub board: B,
    /// The cell's side of the flow's store, which keeps the lease, and reads every organisation's place and which hold cards due.
    pub flow: F,
    /// What gives the engine's parts in one organisation.
    pub organisations: O,
}

impl<B, F, O> Engine for CellParts<B, F, O>
where
    B: board_application::Cell,
    F: flow_ports::Cell,
    O: Organisations,
{
    type Within = O::Parts;

    fn hold(
        &self,
        mine: Option<(LeaseNumber, u32)>,
    ) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send {
        hold_lease(&self.flow, mine)
    }

    fn renew(
        &self,
        lease: LeaseNumber,
        failed_beats: u32,
    ) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send {
        renew_lease(&self.flow, lease, failed_beats)
    }

    fn give_back(&self, lease: LeaseNumber) -> impl Future<Output = Result<(), Failure>> + Send {
        give_back_lease(&self.flow, lease)
    }

    fn organisations_followed(
        &self,
    ) -> impl Future<Output = Result<Vec<OrganisationId>, Failure>> + Send {
        organisations_followed(&self.flow)
    }

    fn organisations_with_work(
        &self,
        rest: Option<Time>,
    ) -> impl Future<Output = Result<Vec<OrganisationId>, Failure>> + Send {
        organisations_with_work(&self.board, &self.flow, rest)
    }

    fn in_organisation(
        &self,
        organisation: &OrganisationId,
    ) -> impl Future<Output = Result<O::Parts, Failure>> + Send {
        self.organisations.parts(organisation)
    }
}

/// The engine's parts in one organisation, what its use cases there run on: the board's store, the flow's, those of the attempts and of the effects, and access's, each of that organisation, landing and the exchange (of a code) over the forge that the program built and the engine's keys, which every organisation's parts share, and the organisation itself and its platform's actor. It holds no policy, so that each advance is judged by the one in force.
pub struct EngineParts<B, F, T, E, A, S> {
    /// The board's store.
    pub board: B,
    /// The flow's store, which writes in the board's units.
    pub flow: F,
    /// The flow's store of the attempts of the organisation's turns, which writes in the board's units.
    pub attempts: T,
    /// The flow's store of the effects that the organisation owes, which writes in the board's units.
    pub effects: E,
    /// Access's store, which keeps the actor of each person of the policy, and the consents and the installations that they bind.
    pub access: A,
    /// Landing, over the forge that the program built.
    pub landing: Arc<Landing>,
    /// The exchange (of a code) for the program's app, over the forge that the program built: none where the program was told no client of its app, and no installation is bound then.
    pub exchange: Option<Arc<AppExchange>>,
    /// The organisation, which a turn's work order names.
    pub organisation: OrganisationId,
    /// The organisation's platform's actor, which the platform's moves are made by.
    pub actor: ActorId,
    /// The engine's own keys, of which one signs each offer's work order: never those by which the program that answers a pool's calls signs, so that such a program cannot write an order.
    pub signatures: S,
}

impl<B, F, T, E, A, S> InOrganisation for EngineParts<B, F, T, E, A, S>
where
    B: Inbox,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
    E: Effects<Unit = B::Unit>,
    A: Installations<Unit = B::Unit>,
    S: Signatures,
{
    fn make_unsigned_due(
        &self,
        lease: LeaseNumber,
    ) -> impl Future<Output = Result<Looking, Failure>> + Send {
        make_unsigned_due(&self.board, &self.flow, &self.attempts, lease)
    }

    fn take(&self, lease: LeaseNumber) -> impl Future<Output = Result<Taking, Failure>> + Send {
        take_once(self, lease)
    }

    fn keep_untaken(
        &self,
        lease: LeaseNumber,
    ) -> impl Future<Output = Result<Option<ArrivalNumber>, Failure>> + Send {
        keep_untaken(&self.board, &self.flow, &self.access, lease)
    }

    fn follow(
        &self,
        lease: LeaseNumber,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<Following, Failure>> + Send {
        follow_once(&self.board, &self.flow, lease, limit)
    }

    fn due(&self, limit: NonZeroU16) -> impl Future<Output = Result<Vec<CardId>, Failure>> + Send {
        cards_due(&self.board, &self.flow, limit)
    }

    fn advance(
        &self,
        lease: LeaseNumber,
        card: CardId,
    ) -> impl Future<Output = Result<Advanced, Failure>> + Send {
        advance(self, lease, card)
    }

    fn owed(
        &self,
        limit: NonZeroU16,
        rest: Option<Time>,
    ) -> impl Future<Output = Result<Vec<KeptEffect>, Failure>> + Send {
        effects_due(self, limit, rest)
    }

    fn perform(
        &self,
        effect: EffectId,
        rest: &mut Option<Rest>,
    ) -> impl Future<Output = Result<Performed, Failure>> + Send {
        perform(self, effect, rest)
    }

    fn keep_untried(&self, effect: EffectId) -> impl Future<Output = Result<(), Failure>> + Send {
        keep_untried(self, effect)
    }

    fn keep_failure(
        &self,
        lease: LeaseNumber,
        card: CardId,
    ) -> impl Future<Output = Result<Failing, Failure>> + Send {
        keep_failure(&self.board, &self.flow, lease, card)
    }
}
