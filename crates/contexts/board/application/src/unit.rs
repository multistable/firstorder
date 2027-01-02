// SPDX-License-Identifier: Apache-2.0
//! The calls of the board's store that a context above makes in a unit that it opened, and its reads outside any unit, a card, the feed, a replay, every organisation's head and the newest number of its inbox, which a door or a context above reaches here without naming the port: each passes to the store's port, to its inbox's or to its cell's side, as the port says it.

use std::num::NonZeroU16;

use board_ports::{
    Arrival, ArrivalNumber, Cell, Failure, Followed, Inbox, KeptArrival, Locking, Read, Replay,
    Store,
};
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{CardId, Seq};
use wire::log::Entry;

/// Begins a unit of the board's store, as [`Store::begin`] says: another context's store whose unit is the same type writes in it, so that what it keeps is kept or lost with the board's lines.
///
/// # Errors
///
/// The store's failure, as [`Store::begin`] says.
pub async fn begin<S: Store>(store: &S) -> Result<S::Unit, Failure> {
    store.begin().await
}

/// Keeps all that `unit` wrote, as [`Store::finish`] says.
///
/// # Errors
///
/// The store's failure, as [`Store::finish`] says.
pub async fn finish<S: Store>(store: &S, unit: S::Unit) -> Result<(), Failure> {
    store.finish(unit).await
}

/// Locks `card`, and returns it folded from its lines, as [`Store::lock`] says.
///
/// # Errors
///
/// The store's failure, as [`Store::lock`] says.
pub async fn lock<S: Store>(
    store: &S,
    unit: S::Unit,
    card: CardId,
) -> Result<(S::Unit, Option<Read>), Failure> {
    store.lock(unit, card).await
}

/// Locks `card` where no other unit holds its lock, and else answers at once, as [`Store::lock_if_free`] says: what it found, a [`Locking`].
///
/// # Errors
///
/// The store's failure, as [`Store::lock_if_free`] says: never one for a lock that another unit holds.
pub async fn lock_if_free<S: Store>(
    store: &S,
    unit: S::Unit,
    card: CardId,
) -> Result<Locking<S::Unit>, Failure> {
    store.lock_if_free(unit, card).await
}

/// Returns the unit's time, as [`Store::now`] says.
///
/// # Errors
///
/// The store's failure, as [`Store::now`] says.
pub async fn now<S: Store>(store: &S, unit: S::Unit) -> Result<(S::Unit, Time), Failure> {
    store.now(unit).await
}

/// Returns every line of `card`, which the unit has locked, as [`Store::lines`] says.
///
/// # Errors
///
/// The store's failure, as [`Store::lines`] says.
pub async fn lines<S: Store>(
    store: &S,
    unit: S::Unit,
    card: CardId,
) -> Result<(S::Unit, Vec<Entry>), Failure> {
    store.lines(unit, card).await
}

/// Returns whether the log holds the start of a turn, as [`Store::turn_begun`] says.
///
/// # Errors
///
/// The store's failure, as [`Store::turn_begun`] says.
pub async fn turn_begun<S: Store>(store: &S, unit: S::Unit) -> Result<(S::Unit, bool), Failure> {
    store.turn_begun(unit).await
}

/// Keeps each of `arrivals` in the organisation's inbox but one that it holds already, as [`Inbox::keep_arrivals`] says.
///
/// # Errors
///
/// The store's failure, as [`Inbox::keep_arrivals`] says.
pub async fn keep_arrivals<S: Inbox>(
    store: &S,
    unit: S::Unit,
    arrivals: &[Arrival],
) -> Result<S::Unit, Failure> {
    store.keep_arrivals(unit, arrivals).await
}

/// Returns the first arrival past `past` that no unit has taken, as [`Inbox::next_arrival`] says. None where the inbox holds none.
///
/// # Errors
///
/// The store's failure, as [`Inbox::next_arrival`] says.
pub async fn next_arrival<S: Inbox>(
    store: &S,
    unit: S::Unit,
    past: Option<ArrivalNumber>,
) -> Result<(S::Unit, Option<KeptArrival>), Failure> {
    store.next_arrival(unit, past).await
}

/// Marks the arrival numbered `number` taken, once, as [`Inbox::take_arrival`] says.
///
/// # Errors
///
/// The store's failure, as [`Inbox::take_arrival`] says.
pub async fn take_arrival<S: Inbox>(
    store: &S,
    unit: S::Unit,
    number: ArrivalNumber,
) -> Result<S::Unit, Failure> {
    store.take_arrival(unit, number).await
}

/// Returns `card` folded from its lines, outside any unit, as [`Store::read_card`] says. None where the store holds no such card.
///
/// # Errors
///
/// The store's failure, as [`Store::read_card`] says.
pub async fn read_card<S: Store>(store: &S, card: CardId) -> Result<Option<Read>, Failure> {
    store.read_card(card).await
}

/// Returns the lines after `after`, at most `limit` of them, with the head, outside any unit, as [`Store::follow`] says.
///
/// # Errors
///
/// The store's failure, as [`Store::follow`] says.
pub async fn follow<S: Store>(
    store: &S,
    after: Option<Seq>,
    limit: NonZeroU16,
) -> Result<Followed, Failure> {
    store.follow(after, limit).await
}

/// Folds every card from its lines, outside any unit, and compares each fold with the card as kept, as [`Store::replay`] says.
///
/// # Errors
///
/// The store's failure, as [`Store::replay`] says.
pub async fn replay<S: Store>(store: &S) -> Result<Replay, Failure> {
    store.replay().await
}

/// Returns the head of each organisation's log that the store keeps one of, by the organisations' ascending ids, bound to no organisation and outside any unit, as [`Cell::heads`] says: a head is none where nothing was written in that log.
///
/// # Errors
///
/// The store's failure, as [`Cell::heads`] says.
pub async fn heads<C: Cell>(cell: &C) -> Result<Vec<(OrganisationId, Option<Seq>)>, Failure> {
    cell.heads().await
}

/// Returns the number of the newest arrival of each organisation for which something arrived, by the organisations' ascending ids, bound to no organisation and outside any unit, as [`Cell::newest_arrivals`] says.
///
/// # Errors
///
/// The store's failure, as [`Cell::newest_arrivals`] says.
pub async fn newest_arrivals<C: Cell>(
    cell: &C,
) -> Result<Vec<(OrganisationId, ArrivalNumber)>, Failure> {
    cell.newest_arrivals().await
}
