// SPDX-License-Identifier: Apache-2.0
//! The effects' side of the store: each effect (an act owed outside) that an organisation owes, with its tries and its times, in a unit of the board's store.

use std::future::Future;
use std::num::NonZeroU16;

use flow_domain::{EffectId, EffectKind, KeptEffect};
use wire::Time;
use wire::board::CardId;

use crate::Failure;

/// The sentence of the [`Failure::Misused`] that every store gives for a unit of the effects' side that is not bound to its organisation, bound to another or to none, whatever the call: so that a caller, and the suite, tell it from a call out of order.
pub const NOT_THE_EFFECTS_ORGANISATIONS: &str = "A unit came that is not bound to the store's organisation: a unit keeps and reads the effects of its own organisation alone.";

/// The flow's store of the effects that one organisation owes outside: of a card, one of each kind at the most, from when it is owed until it is removed. It keeps of each its card, its kind, its tries and its times alone. It keeps and reads no other organisation's: one card's id may owe an effect in each of two.
///
/// Its caller writes in a unit of the board's store of the same organisation, which this store names as its own [`Effects::Unit`], as [`Store`](crate::Store) does. A call of a unit that is not bound to the store's organisation, bound to another or to none, fails with [`Failure::Misused`] of [`NOT_THE_EFFECTS_ORGANISATIONS`], whatever the call and before anything else is asked of the unit, and writes nothing.
///
/// A unit locks an effect after the cards' locks and before the pools', in the order that the board's store states, each by ascending card and kind. A call that writes comes after that lock, of the effect that it writes of, or it fails with [`Failure::Misused`]. None asks for the fence, since a try of an effect is held by its row, and not by the engine's lease: whoever settles one judges it by the row, as [`KeptEffect::standing`] says.
///
/// Each call of a unit takes it and gives it back only where it succeeds, so that a unit that met a failure is dropped and never finished. A time is kept as [`Store`](crate::Store) keeps one, and no call reads the unit's own time.
pub trait Effects: Send + Sync {
    /// A unit of the store, which is the board's store's own: dropped before it is finished, it writes nothing.
    type Unit: Send;

    /// Returns the effect of the row `id`, and locks nothing: none where it is owed no more, or is of a kind that a newer program gave.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where the row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn effect(
        &self,
        unit: Self::Unit,
        id: EffectId,
    ) -> impl Future<Output = Result<(Self::Unit, Option<KeptEffect>), Failure>> + Send;

    /// Locks the effect of `kind` that `card` owes until the unit ends, and returns it. A unit that waited for the lock reads what the unit before it kept. None where the card owes none, and then nothing is locked: a caller that is to owe one holds the card's own lock, under which alone an effect of it is owed.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after the lock of an effect of a greater card, or after any lock or time that comes after the effects'; [`Failure::Corrupt`] where the row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn lock_effect(
        &self,
        unit: Self::Unit,
        card: CardId,
        kind: EffectKind,
    ) -> impl Future<Output = Result<(Self::Unit, Option<KeptEffect>), Failure>> + Send;

    /// Keeps that `card` owes an effect of `kind`, due at `at`, with no try, in a row of a new id.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the card's effect of that kind, where the card owes one already, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn owe(
        &self,
        unit: Self::Unit,
        card: CardId,
        kind: EffectKind,
        at: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Keeps the tries and the times of `effect` as they are given, whatever stood before.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the effect, where the store keeps no row of its id, or where one of its times is before the least that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_effect(
        &self,
        unit: Self::Unit,
        effect: &KeptEffect,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Removes `effect`, which is owed no more.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the effect, or where the store keeps no row of its id; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn remove_effect(
        &self,
        unit: Self::Unit,
        effect: &KeptEffect,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns at most `limit` of the organisation's effects whose next try may begin by `at`, as [`KeptEffect::next`] says when, the earliest first and then by ascending id, outside any unit, of what units kept alone. One of a kind that a newer program gave is not among them.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `at` is before the least time that the store keeps; [`Failure::Corrupt`] where a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn due_effects(
        &self,
        at: Time,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<Vec<KeptEffect>, Failure>> + Send;
}
