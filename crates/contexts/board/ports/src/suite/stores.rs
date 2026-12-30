// SPDX-License-Identifier: Apache-2.0
//! What a store's tests hand the suite: the store over a fresh database, and the few things that only they can do. Beside it, [`Twisted`], a store that twists one call of another, which the tests of a store's callers hand to what they test.

mod twisted;

use std::future::Future;
use std::num::NonZeroU16;

use wire::Time;
use wire::access::OrganisationId;
use wire::board::{ActorId, BoardId, CardId, CommandKey};

use crate::{Cell, Inbox, Store};

pub use twisted::{Twist, Twisted};

/// What a store's tests hand each clause: a fresh database with the store's shape, and no row of the board's in it, the store of its organisation over it, the store of another, the cell's side over it, and a unit bound to none. A clause that names another organisation names `beta`, which the store of [`Stores::store`] is not.
pub trait Stores {
    /// The store under test, over the fresh database.
    type Store<'a>: Inbox
    where
        Self: 'a;

    /// The cell's side of the store under test, over the same database.
    type Cell: Cell;

    /// Returns a handle on the store: each call another handle, over the same database.
    fn store(&self) -> Self::Store<'_>;

    /// Returns a handle on the store of the organisation `id`, over the same database, whose units and reads are in that organisation and read the database's clock: each call another handle.
    fn store_of(&self, id: &OrganisationId) -> Self::Store<'_>;

    /// Returns a handle on the store of the organisation `id`, as [`Stores::store_of`] does, run as whoever takes the arrivals of its inbox, which the store may not let whoever keeps them do.
    fn taking_of(&self, id: &OrganisationId) -> Self::Store<'_>;

    /// Returns a handle on the cell's side of the store, over the same database, bound to no organisation: each call another handle.
    fn cell(&self) -> Self::Cell;

    /// Begins a unit bound to no organisation, on the same database, as no store begins one: what a caller that began its unit on a database bound to none hands a store.
    fn unbound(&self) -> impl Future<Output = <Self::Store<'_> as Store>::Unit>;

    /// Returns a handle on the store whose clock is fixed at `at`, to the microsecond, over the same database: each unit of it reads `at` as its time, where a unit of [`Stores::store`] reads the database's clock. Two of its units on one card carry one time, as no two units of a running clock do.
    fn fixed(&self, at: Time) -> Self::Store<'_>;

    /// Returns a handle on the store of the organisation `id`, as [`Stores::store_of`] does, whose clock is fixed at `at`, as [`Stores::fixed`] fixes it: with it, units of two organisations carry one time.
    fn fixed_of(&self, id: &OrganisationId, at: Time) -> Self::Store<'_>;

    /// Runs `first` and `second` at once, until both end, and returns what each answered.
    fn both<A: Future, B: Future>(
        &self,
        first: A,
        second: B,
    ) -> impl Future<Output = (A::Output, B::Output)>;

    /// Returns once a unit of the store waits for a lock that another unit holds. It fails the clause where none comes to wait within two seconds.
    fn waiting(&self) -> impl Future<Output = ()>;

    /// Writes `row` as kept, outside any unit, as no unit may.
    fn write_by_hand(&self, row: ByHand) -> impl Future<Output = ()>;
}

/// What a clause writes by hand into the store: a number brought near its bound, which no store reaches in a test's time, a line that a newer program wrote, or what a key holds, as a program may have written it or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ByHand {
    /// The log's head, the `seq` of its last line, and the last line moved there with it.
    Head(u64),
    /// The number of a line, by its `seq`, moved to another, and the head left as it is.
    Seq(u64, u64),
    /// The text of a line's payload, by the line's `seq`, and nothing else of its row: what whoever can write the table does to change what the log says.
    Payload(u64, String),
    /// The number of the policy that judged a line, by the line's `seq`: a number past its type's bounds, 0 among them, leaves a row that is no line.
    Policy(u64, u64),
    /// The time of a line, by the line's `seq`, moved to an instant past what microseconds since 1970 in 64 bits count, where the store can hold one: it leaves a row that is no line.
    Far(u64),
    /// A line, by its `seq`, taken out of the log, and the head left as it is.
    Removed(u64),
    /// The number that a board's next card takes.
    NextNumber(BoardId, u64),
    /// A card's revision, as the store keeps it beside its lines.
    Revision(CardId, u64),
    /// A card's board, as the store keeps it beside its lines: a board that a policy kept.
    Board(CardId, BoardId),
    /// A card's number on its board, as the store keeps it beside its lines.
    Number(CardId, u64),
    /// The locator of each link of a card, as the store keeps it beside its lines.
    Locator(CardId, String),
    /// Every link of a card, as the store keeps them beside its lines, gone: what a program that keeps none leaves.
    Unlinked(CardId),
    /// What the store keeps of a card beside its lines, its links among it, gone, and its lines left: what a store that lost the card's row holds.
    Unkept(CardId),
    /// A line, of a kind and a shape that this program may not know, with the next `seq`, an empty payload and its place in the log's chain, as the store that a newer program runs keeps it: on a card, at the card's next revision and with its board, or, where it names none, about the organisation, with no card, no revision and no board.
    Line {
        /// The card that it is about, where it is about one.
        card: Option<CardId>,
        /// Its kind.
        kind: String,
        /// The shape of its kind that it was written in.
        v: NonZeroU16,
    },
    /// What an actor's key holds, kept at the database's time: the card that its command was sent to, and the texts of the command and of its receipt.
    Kept {
        /// The key's actor.
        actor: ActorId,
        /// The key.
        key: CommandKey,
        /// The card that the command was sent to.
        card: CardId,
        /// The command's text.
        command: String,
        /// The receipt's text.
        receipt: String,
    },
}
