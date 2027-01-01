// SPDX-License-Identifier: Apache-2.0
//! The store's port: the fence for the engine's lease, the engine's place in the feed, and each card's due time with since when its step has failed and whether it waits for a pool or for its organisation to be resumed, in a unit of the board's store, and the cards due by a time, read outside one.

use std::future::Future;
use std::num::{NonZeroU16, NonZeroU64};

use flow_domain::LeaseNumber;
use wire::Time;
use wire::board::{CardId, Seq};

use crate::{Failure, Taken};

/// The sentence of the [`Failure::Misused`] that every store gives for a unit that is not bound to its organisation, bound to another or to none, whatever the call: so that a caller, and the suite, tell it from a call out of order.
pub const NOT_ITS_ORGANISATIONS: &str = "A unit came that is not bound to the store's organisation: a unit is fenced for the lease, and keeps and reads the engine's place and the cards' due times, of its own organisation alone.";

/// The flow's store, of one organisation: what keeps the engine's place in the organisation's feed and when each of the organisation's cards is next due, with since when the card's step has failed, in units fenced for the engine's lease. It keeps and reads no other organisation's place or due times: one card's id may be due in each of two organisations, each at its own time, and the engine has a place in each.
///
/// What a caller writes, it writes in a unit of the board's store of the same organisation, which this store names as its own [`Store::Unit`], so that what it keeps is kept or lost with the board's lines, and the board's store begins and finishes it. A call of a unit that is not bound to the store's organisation, bound to another or to none, fails with [`Failure::Misused`] of [`NOT_ITS_ORGANISATIONS`], whatever the call and before anything else is asked of the unit, and writes nothing.
///
/// The lease is no organisation's, so no call here claims it, renews it or gives it back: the cell's side does, [`Cell`](crate::Cell), in a unit of its own. Of these two, the first compiles, since a store has the call `place`, and the second, which claims the lease, is refused:
///
/// ```
/// async fn placed<S: firstorder_flow_ports::Store>(store: &S, unit: S::Unit) {
///     let _ = store.place(unit).await;
/// }
/// ```
///
/// ```compile_fail,E0599
/// async fn claimed<S: firstorder_flow_ports::Store>(store: &S, unit: S::Unit) {
///     let _ = store.claim(unit).await;
/// }
/// ```
///
/// A unit takes its locks in the order that the board's store states, and the fleet's lock, which [`Store::fence`] takes, comes after the cards' and before the board's time and its head. Every other call of a unit but [`Store::make_place`] and [`Store::taken`] comes after `fence`, which checks that the lease is the caller's, and which a unit takes once. A call out of that order fails with [`Failure::Misused`].
///
/// Each call of a unit takes it and gives it back only where it succeeds, so that a unit that met a failure is dropped and never finished.
///
/// A store keeps a time to the microsecond, what is finer dropped, and keeps exactly every time from 24 November 4714 BC, 00:00:00 UTC, to the greatest that a time holds. A call given a time before that fails with [`Failure::Misused`], and keeps nothing: what a store keeps, it reads back. No call reads the unit's own time.
///
/// [`Store::due`], which needs no unit, takes a connection of its own.
pub trait Store: Send + Sync {
    /// A unit of the store, which is the board's store's own: dropped before it is finished, it writes nothing.
    type Unit: Send;

    /// Fences the unit for the lease numbered `number`, where that lease is the last that a kept unit claimed, whether or not it ran out since: it locks the fleet until the unit ends, so that no lease is claimed meanwhile, and every write of the unit, before the fence or after it, is kept only while the lease is the caller's.
    ///
    /// It fences only a unit that calls it: the engine's own lines in the board's store are fenced only where the engine's unit calls it before it finishes, which is the caller's part.
    ///
    /// # Errors
    ///
    /// [`Failure::Superseded`] where a later lease was claimed, or none numbered `number` was; [`Failure::Misused`] for a second fence, or after the board's time or head; [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn fence(
        &self,
        unit: Self::Unit,
        number: LeaseNumber,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Makes the engine's place in the feed of an organisation that the unit makes, before the first line (of the log), so that the organisation is kept with its place or not at all. It takes no fence and no lock of the unit's order, at any time of the unit: until the unit is kept, no engine reads the organisation. A place that is there already is left where it is.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`], [`Failure::Lost`] or [`Failure::Corrupt`] as anywhere.
    fn make_place(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns the engine's place in the organisation's feed: the `seq` of the last line (of the log) that it followed there. None where it has followed none. A place that the engine has moved stays locked from its read until the unit ends, so that no other unit moves it meanwhile, and so does one made at none, as [`Store::make_place`] makes it. A place that no unit has made holds no lock: another may make it meanwhile, and [`Store::mark_due`] then moves it only past where that one left it, or is [`Failure::Misused`]; of two units that make it at once, the second waits for the first.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before `fence`; [`Failure::Corrupt`] where the place is no line's number; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn place(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Seq>), Failure>> + Send;

    /// Returns the last arrival that the engine took, or set aside, in the organisation's inbox. None where there is none. It takes no fence and locks nothing, since which card an arrival is of, whose lock comes before the fence, is known only once the arrival is read: a unit that acts on what it reads here is fenced after, and [`Store::take_to`] then moves it only forward.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where what is kept is no arrival's number; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn taken(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Taken>), Failure>> + Send;

    /// Keeps `last` as the last arrival that the engine took, or set aside, in the unit that does so, and leaves how far the engine followed the log as it is.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before `fence`, or where `last` is not past the last taken; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn take_to(
        &self,
        unit: Self::Unit,
        last: Taken,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Counts one more failure of the taking of the arrival numbered `arrival`, and returns how many are counted of it. The store counts of one arrival at a time in an organisation, the last that failed: the count of another begins at 1. It leaves what is taken as it is.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before `fence`; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn count_failure(
        &self,
        unit: Self::Unit,
        arrival: NonZeroU64,
    ) -> impl Future<Output = Result<(Self::Unit, u32), Failure>> + Send;

    /// Makes each of `cards` due at `at`, where it is due at no earlier time, and leaves since when its step has failed as it was. A card named twice is made due once. The engine's place stays where it is.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before `fence`, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn make_due(
        &self,
        unit: Self::Unit,
        cards: &[CardId],
        at: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Makes each of `cards` due at `at`, as [`Store::make_due`] does, and moves the engine's place on to `through`, in the one unit, so that a line (of the log) that the engine followed has made its card due by the time that its place is past the line.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before `fence`, where `through` is not past the engine's place, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn mark_due(
        &self,
        unit: Self::Unit,
        cards: &[CardId],
        at: Time,
        through: Seq,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns when `card` is next due, to the microsecond. None where it is due at no time. The engine never asks it: the suite and the tests read by it what a unit kept.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before `fence`; [`Failure::Corrupt`] where the time kept is past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn due_at(
        &self,
        unit: Self::Unit,
        card: CardId,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Time>), Failure>> + Send;

    /// Keeps `due` as when `card` is next due, to the microsecond, whatever it was before: none where it is due at no time. It clears since when the card has failed, since a unit keeps a due time only where the card's step succeeded; one that failed is kept by [`Store::keep_failing`]. The card waits for no pool then, and for no resuming of its organisation: one that does is kept by [`Store::await_pool`] or by [`Store::await_resume`].
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before `fence`, or where `due` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_due(
        &self,
        unit: Self::Unit,
        card: CardId,
        due: Option<Time>,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Keeps that the offer of `card` found no pool at `at`, and `due` as when the card is next due, each to the microsecond, and clears since when the card has failed, as [`Store::keep_due`] does: the card waits for its organisation's first pool. It is due from when the store keeps that the organisation has a pool, whichever of the two was kept first, whatever `due` says, until a call here, of [`Store::keep_due`], of [`Store::await_resume`] or of [`Store::keep_failing`] keeps the card again. [`Store::make_due`] and [`Store::mark_due`] leave it waiting, and [`Store::due_at`] answers `due` alone.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before `fence`, or where `at` or `due` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn await_pool(
        &self,
        unit: Self::Unit,
        card: CardId,
        at: Time,
        due: Option<Time>,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Keeps that the pause of the organisation kept back the offer of `card` at `at`, to the microsecond, and that the card is due at no time, and clears since when the card has failed and that it waits for a pool, as [`Store::keep_due`] does: the card waits for its organisation to be resumed. [`Store::make_resumed_due`] makes it due, until a call here, of [`Store::keep_due`], of [`Store::await_pool`] or of [`Store::keep_failing`] keeps the card again. [`Store::make_due`] and [`Store::mark_due`] make it due as any other card, and leave it waiting.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before `fence`, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn await_resume(
        &self,
        unit: Self::Unit,
        card: CardId,
        at: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Makes each card of which the store keeps an attempt, offered, claimed or leaving, due at `at`, as [`Store::make_due`] does, and no other card: those that have something to stop once the organisation is paused.
    ///
    /// # Errors
    ///
    /// As [`Store::make_due`] fails.
    fn make_attempted_due(
        &self,
        unit: Self::Unit,
        at: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Makes each card that waits for its organisation to be resumed, as [`Store::await_resume`] keeps it, due at `at`, as [`Store::make_due`] does, and waiting for that no more; and no other card.
    ///
    /// # Errors
    ///
    /// As [`Store::make_due`] fails.
    fn make_resumed_due(
        &self,
        unit: Self::Unit,
        at: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns since when the step of `card` has failed without a success, to the microsecond. None where its last step succeeded, or where nothing was kept of it.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before `fence`; [`Failure::Corrupt`] where the time kept is past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn failing_since(
        &self,
        unit: Self::Unit,
        card: CardId,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Time>), Failure>> + Send;

    /// Keeps `since` as when the step of `card` began to fail, and `due` as when the card is next due, each to the microsecond and whatever it was before. [`Store::make_due`] and [`Store::mark_due`] leave `since` as it is, and [`Store::keep_due`] clears it.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before `fence`, or where `since` or `due` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_failing(
        &self,
        unit: Self::Unit,
        card: CardId,
        since: Time,
        due: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns the organisation's cards due by `at`, outside any unit, the earliest due first and, among those due at one time, by ascending id, at most `limit` of them. Where the organisation has a pool, the cards that waited for one are among them, each in the place of its own due time, those of none last. It reads only what a unit kept.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn due(
        &self,
        at: Time,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<Vec<CardId>, Failure>> + Send;
}
