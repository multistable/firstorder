// SPDX-License-Identifier: Apache-2.0
//! The board's store on Postgres, with a unit's end that the test chooses: a connection that goes as the unit is being kept, after keeping it or before, which no test can cut at that moment, or a database that refuses to keep it.

use std::collections::BTreeMap;
use std::num::{NonZeroU16, NonZeroU32};

use board_infrastructure::PostgresStore;
use board_ports::{
    CardNamed, Chained, Facts, Failure, Followed, KeptObject, KeptPolicy, KeptReceipt, Line,
    ListReader, ListedAsks, ListedCards, Locking, Paged, PolicyAndObject, PolicyAndObjects, Read,
    Replay, Store, Wanted, WithLines,
};
use wire::Time;
use wire::board::{
    ActorId, BoardId, CardFilter, CardId, Command, CommandKey, PolicyNumber, Receipt, Seq,
};
use wire::log::Entry;
use wire::object::Id;

/// How [`Lossy`] ends a unit that it is asked to finish.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Ends {
    /// It keeps the unit, then answers that the connection went.
    KeptThenLost,
    /// It drops the unit, then answers that the connection went.
    DroppedThenLost,
    /// It drops the unit, then answers that the database refused to keep it.
    Refused,
}

/// The board's store on Postgres, but for [`Store::finish`], which ends the unit as `ends` says.
pub(crate) struct Lossy {
    /// The store that every other call passes to.
    pub(crate) store: PostgresStore,
    /// How it ends a unit.
    pub(crate) ends: Ends,
}

impl Store for Lossy {
    type Unit = <PostgresStore as Store>::Unit;

    async fn begin(&self) -> Result<Self::Unit, Failure> {
        self.store.begin().await
    }

    async fn finish(&self, unit: Self::Unit) -> Result<(), Failure> {
        match self.ends {
            Ends::KeptThenLost => {
                self.store.finish(unit).await?;
                Err(Failure::Lost)
            }
            Ends::DroppedThenLost => {
                drop(unit);
                Err(Failure::Lost)
            }
            Ends::Refused => {
                drop(unit);
                Err(Failure::Corrupt(
                    "The database refused to keep the unit, as the test asks.".to_owned(),
                ))
            }
        }
    }

    async fn receipt(
        &self,
        unit: Self::Unit,
        actor: ActorId,
        key: &CommandKey,
    ) -> Result<(Self::Unit, Option<KeptReceipt>), Failure> {
        self.store.receipt(unit, actor, key).await
    }

    async fn lock_board(
        &self,
        unit: Self::Unit,
        board: &BoardId,
    ) -> Result<(Self::Unit, NonZeroU32), Failure> {
        self.store.lock_board(unit, board).await
    }

    async fn lock(
        &self,
        unit: Self::Unit,
        card: CardId,
    ) -> Result<(Self::Unit, Option<Read>), Failure> {
        self.store.lock(unit, card).await
    }

    async fn lock_if_free(
        &self,
        unit: Self::Unit,
        card: CardId,
    ) -> Result<Locking<Self::Unit>, Failure> {
        self.store.lock_if_free(unit, card).await
    }

    async fn lines(
        &self,
        unit: Self::Unit,
        card: CardId,
    ) -> Result<(Self::Unit, Vec<Entry>), Failure> {
        self.store.lines(unit, card).await
    }

    async fn turn_begun(&self, unit: Self::Unit) -> Result<(Self::Unit, bool), Failure> {
        self.store.turn_begun(unit).await
    }

    async fn now(&self, unit: Self::Unit) -> Result<(Self::Unit, Time), Failure> {
        self.store.now(unit).await
    }

    async fn facts(
        &self,
        unit: Self::Unit,
        wanted: &Wanted,
    ) -> Result<(Self::Unit, Facts), Failure> {
        self.store.facts(unit, wanted).await
    }

    async fn append(
        &self,
        unit: Self::Unit,
        lines: &[Line],
    ) -> Result<(Self::Unit, Vec<Entry>), Failure> {
        self.store.append(unit, lines).await
    }

    async fn keep_receipt(
        &self,
        unit: Self::Unit,
        actor: ActorId,
        key: &CommandKey,
        card: CardId,
        command: &Command,
        receipt: &Receipt,
    ) -> Result<Self::Unit, Failure> {
        self.store
            .keep_receipt(unit, actor, key, card, command, receipt)
            .await
    }

    async fn lock_policy(&self, unit: Self::Unit) -> Result<Self::Unit, Failure> {
        self.store.lock_policy(unit).await
    }

    async fn keep_policy(
        &self,
        unit: Self::Unit,
        files: &BTreeMap<String, String>,
    ) -> Result<(Self::Unit, PolicyNumber), Failure> {
        self.store.keep_policy(unit, files).await
    }

    async fn policy(&self, unit: Self::Unit) -> Result<(Self::Unit, Option<KeptPolicy>), Failure> {
        self.store.policy(unit).await
    }

    async fn policy_and_object(
        &self,
        unit: Self::Unit,
        collection: &str,
        id: &Id,
    ) -> Result<(Self::Unit, Option<PolicyAndObject>), Failure> {
        self.store.policy_and_object(unit, collection, id).await
    }

    async fn policy_and_objects(
        &self,
        unit: Self::Unit,
        collection: &str,
    ) -> Result<(Self::Unit, Option<PolicyAndObjects>), Failure> {
        self.store.policy_and_objects(unit, collection).await
    }

    async fn keep_object(
        &self,
        unit: Self::Unit,
        collection: &str,
        id: &Id,
        object: &KeptObject,
    ) -> Result<Self::Unit, Failure> {
        self.store.keep_object(unit, collection, id, object).await
    }

    async fn begin_on(
        &self,
        named: &CardNamed,
    ) -> Result<(Self::Unit, Option<WithLines>), Failure> {
        self.store.begin_on(named).await
    }

    async fn read_card(&self, card: CardId) -> Result<Option<Read>, Failure> {
        self.store.read_card(card).await
    }

    async fn read_numbered(
        &self,
        board: &BoardId,
        number: NonZeroU32,
    ) -> Result<Option<Read>, Failure> {
        self.store.read_numbered(board, number).await
    }

    async fn linked(&self, address: &str) -> Result<Vec<CardId>, Failure> {
        self.store.linked(address).await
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
        self.store.chained(after, limit).await
    }

    async fn replay(&self) -> Result<Replay, Failure> {
        self.store.replay().await
    }
}
