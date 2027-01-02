// SPDX-License-Identifier: Apache-2.0
//! A store that passes every call to the store that it wraps but one, which it twists: so a test of a store's caller brings about an order, a failure or a read that a store gives only at a moment that no test chooses, or only once a newer program wrote to it.

use std::collections::{BTreeMap, VecDeque};
use std::num::{NonZeroU16, NonZeroU32};
use std::sync::{Mutex, PoisonError};

use crate::{
    Arrival, ArrivalNumber, CardNamed, Chained, Facts, Failure, Followed, Inbox, KeptArrival,
    KeptObject, KeptPolicy, KeptReceipt, Line, ListReader, ListedAsks, ListedCards, Locking, Paged,
    PolicyAndObject, PolicyAndObjects, Read, Replay, Store, Wanted, WithLines,
};
use wire::Time;
use wire::board::{
    ActorId, BoardId, CardFilter, CardId, Command, CommandKey, PolicyNumber, Receipt, Seq,
};
use wire::log::Entry;
use wire::object::Id;

/// A store, `S`, with one call twisted.
pub struct Twisted<S: Store> {
    /// The store that every call passes to.
    store: S,
    /// The call twisted, and how.
    twist: Twist<S::Unit>,
}

/// Which call a [`Twisted`] store twists, and how, over a store whose unit is `U`.
pub enum Twist<U> {
    /// After a read of a card, of the cards that hold a link to an address, or of a run of the log for its chain, outside any unit, the unit held here finishes, once: what it made is kept between that read and what the caller does next.
    FinishedAfterTheRead(Mutex<Option<U>>),
    /// After each read of the last policy kept, the next of these files is kept as a policy, in a unit of its own, where it is some, until none is left: so a policy is kept between that read and the next.
    KeptAfterThePolicy(Mutex<VecDeque<Option<BTreeMap<String, String>>>>),
    /// A key's lock reads this receipt under the key.
    Kept(Box<KeptReceipt>),
    /// `finish` keeps the unit, and answers that the connection went.
    KeptThenLost,
    /// `finish` drops the unit, which keeps nothing, and answers that the connection went.
    DroppedThenLost,
    /// The read of the unit's time fails so.
    FailedAtNow(Failure),
    /// A card's lock, and its read by its number, read a line that a newer program wrote on it.
    Newer,
}

/// Returns the read of a card of `board` that holds a line that a newer program wrote, which [`Twist::Newer`] gives.
fn newer(board: BoardId) -> Read {
    Read::Newer {
        board,
        kind: "card.weighed".to_owned(),
        v: NonZeroU16::MIN,
    }
}

/// Returns what [`Twist::Newer`] gives for a card that the store reads as `read`: the read of a card of the same board that holds a line that a newer program wrote.
fn turned_newer(read: Read) -> Read {
    match read {
        Read::Card(card) => newer(card.board),
        Read::Newer {
            board,
            kind: _,
            v: _,
        } => newer(board),
    }
}

impl<S: Store> Twisted<S> {
    /// Returns `store` with `twist`.
    pub const fn new(store: S, twist: Twist<S::Unit>) -> Self {
        Self { store, twist }
    }

    /// Finishes the unit that [`Twist::FinishedAfterTheRead`] holds, where it holds one still.
    ///
    /// # Errors
    ///
    /// As the store's `finish` fails.
    async fn finish_held(&self) -> Result<(), Failure> {
        let holding = match &self.twist {
            Twist::FinishedAfterTheRead(held) => {
                held.lock().unwrap_or_else(PoisonError::into_inner).take()
            }
            Twist::KeptAfterThePolicy(_)
            | Twist::Kept(_)
            | Twist::KeptThenLost
            | Twist::DroppedThenLost
            | Twist::FailedAtNow(_)
            | Twist::Newer => None,
        };
        if let Some(unit) = holding {
            self.store.finish(unit).await?;
        }
        Ok(())
    }
}

impl<S: Store> Store for Twisted<S> {
    type Unit = S::Unit;

    async fn begin(&self) -> Result<S::Unit, Failure> {
        self.store.begin().await
    }

    async fn finish(&self, unit: S::Unit) -> Result<(), Failure> {
        match &self.twist {
            Twist::KeptThenLost => {
                self.store.finish(unit).await?;
                Err(Failure::Lost)
            }
            Twist::DroppedThenLost => {
                drop(unit);
                Err(Failure::Lost)
            }
            Twist::FinishedAfterTheRead(_)
            | Twist::KeptAfterThePolicy(_)
            | Twist::Kept(_)
            | Twist::FailedAtNow(_)
            | Twist::Newer => self.store.finish(unit).await,
        }
    }

    async fn receipt(
        &self,
        unit: S::Unit,
        actor: ActorId,
        key: &CommandKey,
    ) -> Result<(S::Unit, Option<KeptReceipt>), Failure> {
        let (unit, found) = self.store.receipt(unit, actor, key).await?;
        match &self.twist {
            Twist::Kept(kept) => Ok((unit, Some(*kept.clone()))),
            Twist::FinishedAfterTheRead(_)
            | Twist::KeptAfterThePolicy(_)
            | Twist::KeptThenLost
            | Twist::DroppedThenLost
            | Twist::FailedAtNow(_)
            | Twist::Newer => Ok((unit, found)),
        }
    }

    async fn lock_board(
        &self,
        unit: S::Unit,
        board: &BoardId,
    ) -> Result<(S::Unit, NonZeroU32), Failure> {
        self.store.lock_board(unit, board).await
    }

    async fn lock(&self, unit: S::Unit, card: CardId) -> Result<(S::Unit, Option<Read>), Failure> {
        let (unit, read) = self.store.lock(unit, card).await?;
        match &self.twist {
            Twist::Newer => Ok((unit, read.map(turned_newer))),
            Twist::FinishedAfterTheRead(_)
            | Twist::KeptAfterThePolicy(_)
            | Twist::Kept(_)
            | Twist::KeptThenLost
            | Twist::DroppedThenLost
            | Twist::FailedAtNow(_) => Ok((unit, read)),
        }
    }

    async fn lock_if_free(&self, unit: S::Unit, card: CardId) -> Result<Locking<S::Unit>, Failure> {
        let locking = self.store.lock_if_free(unit, card).await?;
        match (&self.twist, locking) {
            (Twist::Newer, Locking::Locked(unit, read)) => {
                Ok(Locking::Locked(unit, turned_newer(read)))
            }
            (
                Twist::Newer
                | Twist::FinishedAfterTheRead(_)
                | Twist::KeptAfterThePolicy(_)
                | Twist::Kept(_)
                | Twist::KeptThenLost
                | Twist::DroppedThenLost
                | Twist::FailedAtNow(_),
                locking,
            ) => Ok(locking),
        }
    }

    async fn lines(&self, unit: S::Unit, card: CardId) -> Result<(S::Unit, Vec<Entry>), Failure> {
        self.store.lines(unit, card).await
    }

    async fn turn_begun(&self, unit: S::Unit) -> Result<(S::Unit, bool), Failure> {
        self.store.turn_begun(unit).await
    }

    async fn now(&self, unit: S::Unit) -> Result<(S::Unit, Time), Failure> {
        match &self.twist {
            Twist::FailedAtNow(failure) => Err(failure.clone()),
            Twist::FinishedAfterTheRead(_)
            | Twist::KeptAfterThePolicy(_)
            | Twist::Kept(_)
            | Twist::KeptThenLost
            | Twist::DroppedThenLost
            | Twist::Newer => self.store.now(unit).await,
        }
    }

    async fn facts(&self, unit: S::Unit, wanted: &Wanted) -> Result<(S::Unit, Facts), Failure> {
        self.store.facts(unit, wanted).await
    }

    async fn append(
        &self,
        unit: S::Unit,
        lines: &[Line],
    ) -> Result<(S::Unit, Vec<Entry>), Failure> {
        self.store.append(unit, lines).await
    }

    async fn keep_receipt(
        &self,
        unit: S::Unit,
        actor: ActorId,
        key: &CommandKey,
        card: CardId,
        command: &Command,
        receipt: &Receipt,
    ) -> Result<S::Unit, Failure> {
        self.store
            .keep_receipt(unit, actor, key, card, command, receipt)
            .await
    }

    async fn lock_policy(&self, unit: S::Unit) -> Result<S::Unit, Failure> {
        self.store.lock_policy(unit).await
    }

    async fn keep_policy(
        &self,
        unit: S::Unit,
        files: &BTreeMap<String, String>,
    ) -> Result<(S::Unit, PolicyNumber), Failure> {
        self.store.keep_policy(unit, files).await
    }

    async fn policy(&self, unit: S::Unit) -> Result<(S::Unit, Option<KeptPolicy>), Failure> {
        let (unit, kept) = self.store.policy(unit).await?;
        let keeping = match &self.twist {
            Twist::KeptAfterThePolicy(next) => next
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .pop_front()
                .flatten(),
            Twist::FinishedAfterTheRead(_)
            | Twist::Kept(_)
            | Twist::KeptThenLost
            | Twist::DroppedThenLost
            | Twist::FailedAtNow(_)
            | Twist::Newer => None,
        };
        if let Some(files) = keeping {
            let other = self.store.begin().await?;
            let other = self.store.lock_policy(other).await?;
            let (other, _) = self.store.keep_policy(other, &files).await?;
            self.store.finish(other).await?;
        }
        Ok((unit, kept))
    }

    async fn policy_and_object(
        &self,
        unit: S::Unit,
        collection: &str,
        id: &Id,
    ) -> Result<(S::Unit, Option<PolicyAndObject>), Failure> {
        self.store.policy_and_object(unit, collection, id).await
    }

    async fn policy_and_objects(
        &self,
        unit: S::Unit,
        collection: &str,
    ) -> Result<(S::Unit, Option<PolicyAndObjects>), Failure> {
        self.store.policy_and_objects(unit, collection).await
    }

    async fn keep_object(
        &self,
        unit: S::Unit,
        collection: &str,
        id: &Id,
        object: &KeptObject,
    ) -> Result<S::Unit, Failure> {
        self.store.keep_object(unit, collection, id, object).await
    }

    async fn begin_on(&self, named: &CardNamed) -> Result<(S::Unit, Option<WithLines>), Failure> {
        let (unit, read) = self.store.begin_on(named).await?;
        self.finish_held().await?;
        let twisted = match (&self.twist, named) {
            (Twist::Newer, CardNamed::Numbered(board, _)) => Some(WithLines {
                read: newer(board.clone()),
                lines: Vec::new(),
            }),
            (Twist::Newer, CardNamed::Id(_))
            | (
                Twist::FinishedAfterTheRead(_)
                | Twist::KeptAfterThePolicy(_)
                | Twist::Kept(_)
                | Twist::KeptThenLost
                | Twist::DroppedThenLost
                | Twist::FailedAtNow(_),
                CardNamed::Id(_) | CardNamed::Numbered(_, _),
            ) => read,
        };
        Ok((unit, twisted))
    }

    async fn read_card(&self, card: CardId) -> Result<Option<Read>, Failure> {
        let read = self.store.read_card(card).await?;
        self.finish_held().await?;
        Ok(read)
    }

    async fn read_numbered(
        &self,
        board: &BoardId,
        number: NonZeroU32,
    ) -> Result<Option<Read>, Failure> {
        let read = self.store.read_numbered(board, number).await?;
        match &self.twist {
            Twist::Newer => Ok(Some(newer(board.clone()))),
            Twist::FinishedAfterTheRead(_)
            | Twist::KeptAfterThePolicy(_)
            | Twist::Kept(_)
            | Twist::KeptThenLost
            | Twist::DroppedThenLost
            | Twist::FailedAtNow(_) => Ok(read),
        }
    }

    async fn linked(&self, address: &str) -> Result<Vec<CardId>, Failure> {
        let cards = self.store.linked(address).await?;
        self.finish_held().await?;
        Ok(cards)
    }

    async fn listed(
        &self,
        reader: &ListReader,
        filter: &CardFilter,
        after: Option<Seq>,
        limit: NonZeroU16,
    ) -> Result<ListedCards, Failure> {
        self.store.listed(reader, filter, after, limit).await
    }

    async fn asks(
        &self,
        reader: &ListReader,
        card: Option<CardId>,
        after: Option<Seq>,
        limit: NonZeroU16,
    ) -> Result<ListedAsks, Failure> {
        self.store.asks(reader, card, after, limit).await
    }

    async fn follow(&self, after: Option<Seq>, limit: NonZeroU16) -> Result<Followed, Failure> {
        self.store.follow(after, limit).await
    }

    async fn page(
        &self,
        after: Option<Seq>,
        card: Option<CardId>,
        limit: NonZeroU16,
    ) -> Result<Vec<Paged>, Failure> {
        self.store.page(after, card, limit).await
    }

    async fn chained(&self, after: Option<Seq>, limit: NonZeroU16) -> Result<Chained, Failure> {
        let run = self.store.chained(after, limit).await?;
        self.finish_held().await?;
        Ok(run)
    }

    async fn replay(&self) -> Result<Replay, Failure> {
        self.store.replay().await
    }
}

/// The inbox as the store that it wraps keeps it: no twist is of one of its calls.
impl<S: Inbox> Inbox for Twisted<S> {
    async fn keep_arrivals(&self, unit: S::Unit, arrivals: &[Arrival]) -> Result<S::Unit, Failure> {
        self.store.keep_arrivals(unit, arrivals).await
    }

    async fn next_arrival(
        &self,
        unit: S::Unit,
        past: Option<ArrivalNumber>,
    ) -> Result<(S::Unit, Option<KeptArrival>), Failure> {
        self.store.next_arrival(unit, past).await
    }

    async fn take_arrival(&self, unit: S::Unit, number: ArrivalNumber) -> Result<S::Unit, Failure> {
        self.store.take_arrival(unit, number).await
    }
}
