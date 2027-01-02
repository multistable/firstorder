// SPDX-License-Identifier: Apache-2.0
//! The attempts' side of the store: each attempt of an organisation's turns that is offered, claimed, or asked to go and not yet gone, with its work order, in a unit of the board's store.

use std::future::Future;

use flow_domain::{KeptAttempt, Queued, Slots};
use wire::Time;
use wire::board::{CardId, Priority, Seq};
use wire::flow::{AttemptRef, SignedOrder, TurnNumber, WorkOrder};
use wire::object::Id;

use crate::Failure;

/// The sentence of the [`Failure::Misused`] that every store gives for a unit of the attempts' side, or of the turn hosts', that is not bound to its organisation, bound to another or to none, whatever the call: so that a caller, and the suite, tell it from a call out of order.
pub const NOT_THE_ATTEMPTS_ORGANISATIONS: &str = "A unit came that is not bound to the store's organisation: a unit keeps and reads the attempts of its own organisation's turns alone.";

/// Where the organisation's next offer (of an attempt) goes, or what holds it back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OfferTo {
    /// To this pool.
    Pool {
        /// Its id.
        id: Id,
        /// How many turns of each kind of session it runs at once.
        slots: Slots,
    },
    /// Nowhere: the organisation is paused.
    Paused,
    /// Nowhere: the organisation has no pool.
    NoPool,
}

/// An offer (of an attempt) as the store keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptOffer {
    /// Its work order, as it reads.
    pub order: WorkOrder,
    /// The text of its work order, byte for byte as the store keeps it, which is what its engine signs: another writing of the same order is another text.
    pub text: String,
    /// When it was offered.
    pub offered: Time,
    /// What it is ordered by in the queue (of offers) of its pool. One that a release left which kept no such thing asked when it was offered, and its card's priority reads as the one of a card of which nobody said any.
    pub queued: Queued,
    /// Whether the store keeps a signature of that text. No claim finds an offer that has none.
    pub is_signed: bool,
}

/// The flow's store of the attempts of one organisation's turns, as the engine writes them: one attempt of a turn at most, from its offer until it is withdrawn (of an offer) or known to be gone, with the work order that a claim is to hand. It keeps and reads no other organisation's: one card's id, and its turn's number, may name an attempt in each of two organisations.
///
/// Its caller writes in a unit of the board's store of the same organisation, which this store names as its own [`Attempts::Unit`], as [`Store`](crate::Store) does. A call of a unit that is not bound to the store's organisation, bound to another or to none, fails with [`Failure::Misused`] of [`NOT_THE_ATTEMPTS_ORGANISATIONS`], whatever the call and before anything else is asked of the unit, and writes nothing.
///
/// A unit locks a card's attempts in the order that the board's store states: after the cards' and the pools' locks, and before the organisation's row, the fleet's lock and the board's time, each card's by ascending id. So the engine never waits for a claim of a pool's while it holds the fleet. Every other call that writes comes after that lock, of the card that it writes of, and after [`Store::fence`](crate::Store::fence), since only the engine makes it; [`Attempts::offer_to`], [`Attempts::pause_line`], [`Attempts::offer_of`] and [`Attempts::unsigned`] write nothing, lock nothing, and may come at any time. A call out of that order fails with [`Failure::Misused`].
///
/// Each call of a unit takes it and gives it back only where it succeeds, so that a unit that met a failure is dropped and never finished. A time is kept as [`Store`](crate::Store) keeps one, and no call reads the unit's own time.
pub trait Attempts: Send + Sync {
    /// A unit of the store, which is the board's store's own: dropped before it is finished, it writes nothing.
    type Unit: Send;

    /// Locks each attempt that the store keeps of `card` until the unit ends, and returns them, by their turn. A unit that waited for the lock reads what the unit before it kept, an attempt that it offered among it, and holds each that it returns: the store locks and reads again until two reads in a row name the same attempts. None where it keeps none, and then nothing is locked: the caller holds the card's own lock, under which alone an attempt of it is offered, and where two units offer one attempt even so, [`Attempts::keep_offer`] answers the second that one stands.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after the lock of the attempts of a card of a greater id, or after any lock or time that comes after the attempts'; [`Failure::Corrupt`] where a row does not read; [`Failure::Busy`] where a third read still names other attempts than the one before it, and for one of two units of which one locks again and each waits for the other; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn lock_attempts(
        &self,
        unit: Self::Unit,
        card: CardId,
    ) -> impl Future<Output = Result<(Self::Unit, Vec<KeptAttempt>), Failure>> + Send;

    /// Returns where an offer (of an attempt) goes now: to the organisation's default pool, the first one made, whatever its slots, which come beside its id; or nowhere, since the organisation is paused, which is answered first, or has no pool. It locks nothing: a claim judges the pause again, under its lock.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where the pool's row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn offer_to(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, OfferTo), Failure>> + Send;

    /// Returns the line (of the log) by which the organisation is paused, by its number, as the kept units left it. None where it is not paused. It locks nothing, so that a unit of the engine's never makes whoever pauses or resumes the organisation wait: what the engine did by an answer that a pause made old is stopped once the engine follows the line of that pause.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where what is kept is no line's number; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn pause_line(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Seq>), Failure>> + Send;

    /// Keeps the attempt that `order` names as offered (of an attempt) at `at`, with `order` as it is, to the pool that it names, `queued` as what it is ordered by there, and with no signature: no claim finds it until [`Attempts::keep_signature`] keeps one. The unit, or none where the store keeps an attempt of that turn already, wherever that attempt is, which stays as it was: the unit is then dropped, and keeps nothing.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `order` is another organisation's than the store's, where the unit has not locked the card's attempts or is not fenced, or where `at` or when the turn asked is before the least time that the store keeps; [`Failure::Corrupt`] where `order` does not write; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_offer(
        &self,
        unit: Self::Unit,
        order: &WorkOrder,
        at: Time,
        queued: Queued,
    ) -> impl Future<Output = Result<Option<Self::Unit>, Failure>> + Send;

    /// Keeps `priority` as the priority of the card of `attempt`, which no pool claimed, whatever stood before: the next claim orders its offer by it. When its turn asked, its work order and its signature stay as they are.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the card's attempts or is not fenced, or where the store keeps no attempt of that turn and that number that no pool claimed; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_priority(
        &self,
        unit: Self::Unit,
        attempt: AttemptRef,
        priority: Priority,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns the offer (of an attempt) of `card` that no pool claimed, that of its last turn where there are more, as the unit left it; none where there is none.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where the row or its work order does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn offer_of(
        &self,
        unit: Self::Unit,
        card: CardId,
    ) -> impl Future<Output = Result<(Self::Unit, Option<KeptOffer>), Failure>> + Send;

    /// Returns each card of the organisation that has an offer (of an attempt) which no pool claimed and whose work order has no signature, once, by ascending id, as the unit left them: those that no claim finds, each for its engine to sign.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn unsigned(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, Vec<CardId>), Failure>> + Send;

    /// Keeps, beside the work order of `attempt`, the signature of `signed` and the key that made it, whatever stood before, so that a claim finds the attempt where it is offered, and is handed both.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the card's attempts or is not fenced, or where the store keeps no such attempt whose work order is the text of `signed`, byte for byte; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_signature(
        &self,
        unit: Self::Unit,
        attempt: AttemptRef,
        signed: &SignedOrder,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Removes the attempt of `turn` of `card`, which no pool claimed, with its work order: the offer (of an attempt) is withdrawn.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the card's attempts or is not fenced, or where the store keeps no attempt of that turn that no pool claimed; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn remove_offer(
        &self,
        unit: Self::Unit,
        card: CardId,
        turn: TurnNumber,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Removes `attempt`, which a pool claimed and which is known to be gone, with its work order, so that its turn's next can be offered. Its caller writes what says that it is gone in the same unit, before it.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the card's attempts or is not fenced, or where the store keeps no attempt of that turn and that number that a pool claimed; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn remove_gone(
        &self,
        unit: Self::Unit,
        attempt: AttemptRef,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Keeps `since` as when the attempt of `turn` of `card`, which a pool claimed, was stopped, whatever stood before. The attempt stays kept, since it is not known to be gone.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the card's attempts or is not fenced, where the store keeps no attempt of that turn that a pool claimed, or where `since` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_stopped(
        &self,
        unit: Self::Unit,
        card: CardId,
        turn: TurnNumber,
        since: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Keeps `since` as when the claim of the attempt of `turn` of `card` lapsed, whatever stood before, and leaves since when it is stopped as it is. The attempt stays kept, since it is not known to be gone.
    ///
    /// # Errors
    ///
    /// As [`Attempts::keep_stopped`] fails.
    fn keep_lapsed(
        &self,
        unit: Self::Unit,
        card: CardId,
        turn: TurnNumber,
        since: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;
}
