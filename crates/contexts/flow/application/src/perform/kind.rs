// SPDX-License-Identifier: Apache-2.0
//! What each kind (of an effect) gives of its own to the one function that performs every effect: its lock, its look, its call, the rest (of the forge) that the call begins, what it records and what it tells, over types of its own for what each finds.

use board_application::Judging;
use flow_domain::KeptEffect;
use landing_application::Failed;
use wire::Time;

use crate::Failure;

/// The rest (of the forge): why an asking failed, and until when the forge is asked nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rest {
    /// Why the forge itself failed the asking.
    pub failed: Failed,
    /// When the rest ends.
    pub until: Time,
}

/// The unit that holds the lock of a kind (of an effect), with what the lock read.
pub(super) type Locked<K> = (<K as Kind>::Unit, <K as Kind>::Held);

/// What is owed still once a try was recorded: what a look of the kind (of an effect) then finds, with the effect as the try leaves it.
pub(super) type Owed<K> = (<K as Kind>::Look, KeptEffect);

/// A kind (of an effect), as [`perform`](super::perform) performs an effect of it: one value, of whoever owes the effect, as its key names them, over what the kind runs on in their organisation. All else is the same for every kind, and that function's alone: the effect's row, the policy in force, the try's number and its end, and the two units with the call in neither.
///
/// Each that is handed a unit gives it back only where it succeeds, so that a unit that met a failure is dropped and never finished.
pub(super) trait Kind: Sync {
    /// The unit of the board's store that it reads and writes in.
    type Unit: Send;
    /// What its lock reads of whoever owes the effect.
    type Held: Send;
    /// What a look finds of whoever owes the effect, where the act is owed: what the call asks for, among it.
    type Look: Send + Sync;
    /// What its call brings back.
    type Answer: Send + Sync;

    /// Locks in `unit` whoever owes the effect, where no other unit holds that lock, and returns what the lock read. None, the unit dropped, where another unit holds it. The unit that begins a try takes this one, before the effect's own lock.
    ///
    /// # Errors
    ///
    /// The store's failure, never one for a lock that another unit holds.
    fn hold_if_free(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<Option<Locked<Self>>, Failure>> + Send;

    /// Locks in `unit` whoever owes the effect, waiting for another unit that holds that lock, and returns what the lock read. The unit that settles a try takes this one, before the effect's own lock.
    ///
    /// # Errors
    ///
    /// The store's failure.
    fn hold(&self, unit: Self::Unit) -> impl Future<Output = Result<Locked<Self>, Failure>> + Send;

    /// Returns `held`, what the unit's lock read, as it stands once the last try of the effect is known to be one that nothing settled, which may have done the act: as it was, where the act may be done again; and, of an act that may not, as the unit then leaves it, which owes the act no more. The unit that begins a try asks this before its look, where there was such a try and the next may begin.
    ///
    /// # Errors
    ///
    /// The store's failure.
    fn unsettled(
        &self,
        unit: Self::Unit,
        held: Self::Held,
    ) -> impl Future<Output = Result<Locked<Self>, Failure>> + Send;

    /// Judges by `judging`, the policy in force, whether the act is owed, given `held`, what the unit's lock read, and returns what it finds: none where the act is owed no more. Each of the two units asks this once it has locked the effect, the one that begins a try before the outside is called, and the one that settles it before [`Kind::record`], which is handed what that one found: so the two never judge apart.
    ///
    /// # Errors
    ///
    /// The store's failure.
    fn look(
        &self,
        unit: Self::Unit,
        judging: &Judging,
        held: Self::Held,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Self::Look>), Failure>> + Send;

    /// Calls the outside once, with no unit open, for what `look` found, and returns what it brought back, a failure of the outside's own among it. It takes the look whole, so that nothing after the call judges by what was found before it.
    fn call(&self, look: Self::Look) -> impl Future<Output = Self::Answer> + Send;

    /// Returns the rest (of the forge) that the call which brought back `answer` by `at` begins, or none where it begins none.
    fn rest(answer: &Self::Answer, at: Time) -> Option<Rest>;

    /// Records in `unit`, at its time `at`, what `tried`, the try that still stands, brought back, `answer`, given `look`, what the unit's own look found; and returns what a look finds once that is written, with the effect as the try leaves it. None where the act is then owed no more.
    ///
    /// # Errors
    ///
    /// [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for, as a line is written; [`Failure::Refused`] where the board refuses a line; and the store's failure.
    fn record(
        &self,
        unit: Self::Unit,
        judging: &Judging,
        look: Self::Look,
        tried: &KeptEffect,
        answer: &Self::Answer,
        at: Time,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Owed<Self>>), Failure>> + Send;

    /// Tells in `unit`, where it is owed and was not told yet, that the tries of `effect` have failed for an hour, given the effect as the unit keeps it, and `look`, what the unit's last look found. `at` is when the last of its tries to fail did: of one that the unit settles, the unit's time; of one that nothing settled, its end.
    ///
    /// # Errors
    ///
    /// As [`Kind::record`] fails.
    fn tell(
        &self,
        unit: Self::Unit,
        judging: &Judging,
        look: &Self::Look,
        effect: &KeptEffect,
        at: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;
}
