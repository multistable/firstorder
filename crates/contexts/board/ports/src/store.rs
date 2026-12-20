// SPDX-License-Identifier: Apache-2.0
//! The store's port: one unit of the store at a time, and the reads that need none.

use std::collections::BTreeMap;
use std::future::Future;
use std::num::{NonZeroU16, NonZeroU32};

use wire::Time;
use wire::board::{BoardId, CardId, Entry, PolicyNumber, Seq};

use crate::{Facts, Fault, Followed, Kept, KeptPolicy, Keyed, Line, Read, Replayed, Wanted};

/// The board's store: what keeps the log, the cards, the receipts and the policies.
///
/// What a caller writes, it writes in a unit of the store: one transaction, begun by [`Store::begin`] and kept by [`Store::finish`], all of whose writes are kept or lost together. A unit takes its locks in one order, its board's, then its card's (two cards by ascending id), then those of the contexts above, then the log's head; it reads the time once, after its locks and before the head, and every line that it writes carries that time. A call out of that order is refused as [`Fault::Misused`], so that two units never wait on each other.
///
/// The reads that need no unit, [`Store::read_card`], [`Store::follow`] and [`Store::replay`], each take a connection of their own.
pub trait Store: Send + Sync {
    /// A unit of the store. Another context's store that names the same unit writes in it, so that its rows are kept or lost with the board's lines. Dropped before [`Store::finish`], it writes nothing.
    type Unit: Send;

    /// Begins a unit.
    ///
    /// # Errors
    ///
    /// [`Fault::Busy`] where no connection is free in time, and [`Fault::Lost`] where the database cannot be reached.
    fn begin(&self) -> impl Future<Output = Result<Self::Unit, Fault>> + Send;

    /// Keeps all that `unit` wrote, and answers once it is durable.
    ///
    /// # Errors
    ///
    /// [`Fault::Lost`] where the connection went before the database answered, [`Fault::Raced`] where another unit kept the same new thing first, and [`Fault::Busy`] where the database broke a tie against this unit; in each case the unit wrote nothing.
    fn finish(&self, unit: Self::Unit) -> impl Future<Output = Result<(), Fault>> + Send;

    /// Returns what the store has kept under `key`, for `command` written as its bytes: the receipt of the same command, as its bytes were written, or that the key was kept for another. None where the key is not kept, or was kept more than 30 days ago. It locks nothing, and comes before every lock.
    ///
    /// # Errors
    ///
    /// [`Fault::Misused`] after a lock, and [`Fault::Busy`] or [`Fault::Lost`] as anywhere.
    fn receipt(
        &self,
        unit: &mut Self::Unit,
        key: &Keyed,
        command: &[u8],
    ) -> impl Future<Output = Result<Option<Kept>, Fault>> + Send;

    /// Locks `board`'s row, first of the unit's locks, and returns the number that the board's next card takes.
    ///
    /// # Errors
    ///
    /// [`Fault::Misused`] after another lock or after the time was read, [`Fault::Busy`] where the lock was not given in time, and [`Fault::Corrupt`] where the store holds no row for the board.
    fn lock_board(
        &self,
        unit: &mut Self::Unit,
        board: &BoardId,
    ) -> impl Future<Output = Result<NonZeroU32, Fault>> + Send;

    /// Locks `card`'s row, and returns the card folded from its lines, read after the lock. None where the store holds no such card, which locks nothing: a second unit that creates it is turned away by [`Fault::Raced`].
    ///
    /// # Errors
    ///
    /// [`Fault::Misused`] after a card of a greater id, after the time was read or after the head, and [`Fault::Busy`] where the lock was not given in time.
    fn lock(
        &self,
        unit: &mut Self::Unit,
        card: CardId,
    ) -> impl Future<Output = Result<Option<Read>, Fault>> + Send;

    /// Returns the unit's time: read from the database's clock once, at the first call, and the same at every call after it.
    ///
    /// # Errors
    ///
    /// [`Fault::Misused`] after the head, and [`Fault::Lost`] as anywhere.
    fn now(&self, unit: &mut Self::Unit) -> impl Future<Output = Result<Time, Fault>> + Send;

    /// Returns the given facts that `wanted` names, read under the locks that the unit holds; a capped tag's count is read under its board's lock.
    ///
    /// # Errors
    ///
    /// [`Fault::Misused`] for a count of a board that the unit has not locked, or before the time was read; [`Fault::Busy`] or [`Fault::Lost`] as anywhere.
    fn facts(
        &self,
        unit: &mut Self::Unit,
        wanted: &Wanted,
    ) -> impl Future<Output = Result<Facts, Fault>> + Send;

    /// Writes `lines`, in their order, and returns them as the log holds them. It locks the head, last of the unit's locks; gives each line the next `seq` from the head, the next revision of its card and the unit's time; folds each card that the lines touch and keeps its row; moves each board's next number on by the cards that the lines create; and tells the followers that the log has grown.
    ///
    /// # Errors
    ///
    /// [`Fault::Misused`] before the time was read, for a line on a card that the unit has not locked, or for a card created without its board's lock; [`Fault::Corrupt`] for a number past its bound; [`Fault::Busy`] or [`Fault::Lost`] as anywhere.
    fn append(
        &self,
        unit: &mut Self::Unit,
        lines: &[Line],
    ) -> impl Future<Output = Result<Vec<Entry>, Fault>> + Send;

    /// Keeps `receipt`, as its bytes are written, under `key`, for `command` written as its bytes. It locks nothing: a second unit that keeps the same new key waits for the first, then meets [`Fault::Raced`].
    ///
    /// # Errors
    ///
    /// [`Fault::Raced`] where another unit kept the key first, and [`Fault::Busy`] or [`Fault::Lost`] as anywhere.
    fn keep_receipt(
        &self,
        unit: &mut Self::Unit,
        key: &Keyed,
        command: &[u8],
        receipt: &[u8],
    ) -> impl Future<Output = Result<(), Fault>> + Send;

    /// Keeps a policy, its files' texts each under its file's name, and returns its number, one more than the last. Each board that it names and the store holds no row for gains one, whose next card takes the number 1; a board's row is never made again.
    ///
    /// # Errors
    ///
    /// [`Fault::Misused`] after a lock of the unit, and [`Fault::Busy`] or [`Fault::Lost`] as anywhere.
    fn keep_policy(
        &self,
        unit: &mut Self::Unit,
        files: &BTreeMap<String, String>,
    ) -> impl Future<Output = Result<PolicyNumber, Fault>> + Send;

    /// Returns the last policy kept. None where none is.
    ///
    /// # Errors
    ///
    /// [`Fault::Busy`] or [`Fault::Lost`] as anywhere.
    fn policy(
        &self,
        unit: &mut Self::Unit,
    ) -> impl Future<Output = Result<Option<KeptPolicy>, Fault>> + Send;

    /// Returns `card` folded from its lines, outside any unit. None where the store holds no such card.
    ///
    /// # Errors
    ///
    /// [`Fault::Busy`] or [`Fault::Lost`] as anywhere.
    fn read_card(&self, card: CardId) -> impl Future<Output = Result<Option<Read>, Fault>> + Send;

    /// Returns the lines after `after`, from the first where it is absent, in `seq` order and at most `limit` of them, with the head, outside any unit. A follower keeps its own place.
    ///
    /// # Errors
    ///
    /// [`Fault::Busy`] or [`Fault::Lost`] as anywhere.
    fn follow(
        &self,
        after: Option<Seq>,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<Followed, Fault>> + Send;

    /// Folds every card from its lines, outside any unit, and compares each fold with the card's kept row.
    ///
    /// # Errors
    ///
    /// [`Fault::Corrupt`] where a line does not read, and [`Fault::Busy`] or [`Fault::Lost`] as anywhere.
    fn replay(&self) -> impl Future<Output = Result<Replayed, Fault>> + Send;
}
