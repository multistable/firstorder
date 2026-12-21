// SPDX-License-Identifier: Apache-2.0
//! A store that passes every call to the store on Postgres but one, which it twists: so a test brings about an order or a failure that the store on Postgres gives only at a moment that no test chooses.

use std::collections::BTreeMap;
use std::num::{NonZeroU16, NonZeroU32};
use std::sync::Mutex;

use board_infrastructure::PostgresStore;
use board_ports::{Facts, Followed, KeptPolicy, KeptReceipt, Line, Replayed, Wanted};
use firstorder_board_application::{Failure, Read, Store};
use wire::Time;
use wire::board::{ActorId, BoardId, CardId, Command, CommandKey, PolicyNumber, Receipt, Seq};
use wire::log::Entry;

/// A unit of the store on Postgres.
pub(crate) type Unit = <PostgresStore as Store>::Unit;

/// The store on Postgres, with one call twisted.
pub(crate) struct Twisted {
    /// The store that every call passes to.
    store: PostgresStore,
    /// The call twisted, and how.
    twist: Twist,
}

/// Which call a [`Twisted`] store twists, and how.
pub(crate) enum Twist {
    /// After a read of a card outside any unit, the unit held here finishes, once: what it made is kept between that read and a lock of the card.
    FinishedAfterTheRead(Mutex<Option<Unit>>),
    /// A key's lock reads this receipt under the key.
    Kept(Box<KeptReceipt>),
}

impl Twisted {
    /// Returns `store` with `twist`.
    pub(crate) const fn new(store: PostgresStore, twist: Twist) -> Self {
        Self { store, twist }
    }
}

impl Store for Twisted {
    type Unit = Unit;

    async fn begin(&self) -> Result<Unit, Failure> {
        self.store.begin().await
    }

    async fn finish(&self, unit: Unit) -> Result<(), Failure> {
        self.store.finish(unit).await
    }

    async fn receipt(
        &self,
        unit: Unit,
        actor: ActorId,
        key: &CommandKey,
    ) -> Result<(Unit, Option<KeptReceipt>), Failure> {
        let (unit, found) = self.store.receipt(unit, actor, key).await?;
        match &self.twist {
            Twist::Kept(kept) => Ok((unit, Some(*kept.clone()))),
            Twist::FinishedAfterTheRead(_) => Ok((unit, found)),
        }
    }

    async fn lock_board(&self, unit: Unit, board: &BoardId) -> Result<(Unit, NonZeroU32), Failure> {
        self.store.lock_board(unit, board).await
    }

    async fn lock(&self, unit: Unit, card: CardId) -> Result<(Unit, Option<Read>), Failure> {
        self.store.lock(unit, card).await
    }

    async fn lines(&self, unit: Unit, card: CardId) -> Result<(Unit, Vec<Entry>), Failure> {
        self.store.lines(unit, card).await
    }

    async fn now(&self, unit: Unit) -> Result<(Unit, Time), Failure> {
        self.store.now(unit).await
    }

    async fn facts(&self, unit: Unit, wanted: &Wanted) -> Result<(Unit, Facts), Failure> {
        self.store.facts(unit, wanted).await
    }

    async fn append(&self, unit: Unit, lines: &[Line]) -> Result<(Unit, Vec<Entry>), Failure> {
        self.store.append(unit, lines).await
    }

    async fn keep_receipt(
        &self,
        unit: Unit,
        actor: ActorId,
        key: &CommandKey,
        card: CardId,
        command: &Command,
        receipt: &Receipt,
    ) -> Result<Unit, Failure> {
        self.store
            .keep_receipt(unit, actor, key, card, command, receipt)
            .await
    }

    async fn keep_policy(
        &self,
        unit: Unit,
        files: &BTreeMap<String, String>,
    ) -> Result<(Unit, PolicyNumber), Failure> {
        self.store.keep_policy(unit, files).await
    }

    async fn policy(&self, unit: Unit) -> Result<(Unit, Option<KeptPolicy>), Failure> {
        self.store.policy(unit).await
    }

    async fn read_card(&self, card: CardId) -> Result<Option<Read>, Failure> {
        let read = self.store.read_card(card).await?;
        let holding = match &self.twist {
            Twist::FinishedAfterTheRead(held) => held.lock().unwrap().take(),
            Twist::Kept(_) => None,
        };
        if let Some(unit) = holding {
            self.store.finish(unit).await?;
        }
        Ok(read)
    }

    async fn follow(&self, after: Option<Seq>, limit: NonZeroU16) -> Result<Followed, Failure> {
        self.store.follow(after, limit).await
    }

    async fn replay(&self) -> Result<Replayed, Failure> {
        self.store.replay().await
    }
}
