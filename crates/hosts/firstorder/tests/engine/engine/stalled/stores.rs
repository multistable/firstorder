// SPDX-License-Identifier: Apache-2.0
//! The stores of an engine that stops at a call: each passes every call to the real one, and the calls of all of them are counted by one stall, which has the engine wait at the call that the test named.
//!
//! Five stores are wrapped, the board's, the flow's, those of the attempts and of the effects, and the flow's cell, and so is what gives the engine its parts in one organisation. Access's store and the board's cell are not. A beat calls the board's cell as it looks which organisations have work, and access's store each time that it reads the policy in force to judge by, as it does to advance a card, to begin a try of an effect and to settle one. Each such call is a read, and the instants before it and after it are those of the wrapped calls that come before it and after it.

mod flow;

use std::collections::BTreeMap;
use std::future::Future;
use std::num::{NonZeroU16, NonZeroU32};
use std::sync::{Arc, Mutex};

use board_application::Read;
use board_ports::{
    Arrival, ArrivalNumber, CardNamed, Chained, Facts, Failure as Board, Followed, KeptArrival,
    KeptObject, KeptPolicy, KeptReceipt, Line, ListReader, ListedAsks, ListedCards, Locking, Paged,
    PolicyAndObject, PolicyAndObjects, Replay, Wanted, WithLines,
};
use flow_application::{KeptAttempt, OfferTo};
use flow_domain::Queued;
use flow_ports::{Failure as Flow, KeptOffer};
use tokio::sync::Notify;
use wire::Time;
use wire::board::{
    ActorId, BoardId, CardFilter, CardId, Command, CommandKey, PolicyNumber, Priority, Receipt, Seq,
};
use wire::flow::{AttemptRef, SignedOrder, TurnNumber, WorkOrder};
use wire::log::Entry;
use wire::object::Id;

/// Where an engine stops, among the calls that it makes of its stores in one beat, counted across them all.
#[derive(Clone, Copy, Debug)]
pub(in crate::engine) enum Stop {
    /// Nowhere: the beat runs to its end.
    Nowhere,
    /// After the call of this number, from 1: the store has acted, and the engine has not heard.
    After(usize),
    /// Before the last of these calls, where the engine makes them one after another: the store has not acted.
    Before(&'static [&'static str]),
    /// After the call that is this many after the first call of this name, which is 0 after itself: the store has acted. So a call of an effect's try is named by its place in the try, whatever the beat did before it.
    Since(&'static str, usize),
}

/// The calls that one engine makes of its stores, and the one at which it stops: every store of the engine shares one.
#[derive(Clone)]
pub(super) struct Stall(Arc<Shared>);

/// What the stores of one engine share.
struct Shared {
    /// Where the engine stops.
    stop: Stop,
    /// The name of each call that it made, in order.
    calls: Mutex<Vec<&'static str>>,
    /// Told once the engine has stopped.
    reached: Notify,
    /// Told once the engine may go on.
    let_go: Notify,
}

impl Stall {
    /// Returns the stall of an engine that made no call yet and stops at `stop`.
    pub(super) fn at(stop: Stop) -> Self {
        Self(Arc::new(Shared {
            stop,
            calls: Mutex::default(),
            reached: Notify::new(),
            let_go: Notify::new(),
        }))
    }

    /// Returns `store` with each of its calls passing through this stall.
    pub(super) fn over<S>(&self, store: S) -> Stalled<S> {
        Stalled {
            store,
            stall: self.clone(),
        }
    }

    /// Returns the names of the calls made so far, in order.
    pub(super) fn calls(&self) -> Vec<&'static str> {
        self.0.calls.lock().unwrap().clone()
    }

    /// Returns once the engine has stopped.
    pub(super) async fn reached(&self) {
        self.0.reached.notified().await;
    }

    /// Lets the engine that stopped go on.
    pub(super) fn let_go(&self) {
        self.0.let_go.notify_one();
    }

    /// Counts the call named `call`, has the store act by `acting`, and returns what it answered; the engine waits, before the store acts or after it, where the stop is there.
    async fn through<T>(&self, call: &'static str, acting: impl Future<Output = T> + Send) -> T {
        self.0.calls.lock().unwrap().push(call);
        let calls = self.calls();
        let (before, after) = match self.0.stop {
            Stop::Nowhere => (false, false),
            Stop::After(number) => (false, calls.len() == number),
            Stop::Before(last) => (calls.ends_with(last), false),
            Stop::Since(first, number) => {
                let since = calls.iter().position(|call| *call == first);
                (
                    false,
                    since.is_some_and(|since| calls.len() == since + number + 1),
                )
            }
        };
        if before {
            self.wait().await;
        }
        let answer = acting.await;
        if after {
            self.wait().await;
        }
        answer
    }

    /// Says that the engine has stopped, and waits until it is let go.
    async fn wait(&self) {
        self.0.reached.notify_one();
        self.0.let_go.notified().await;
    }
}

/// A store of an engine, `S`, each of whose calls passes through the engine's stall.
pub(super) struct Stalled<S> {
    /// The store that every call passes to.
    store: S,
    /// The engine's stall.
    stall: Stall,
}

impl<S: board_ports::Store> board_ports::Store for Stalled<S> {
    type Unit = S::Unit;

    async fn begin(&self) -> Result<S::Unit, Board> {
        self.stall.through("begin", self.store.begin()).await
    }

    async fn finish(&self, unit: S::Unit) -> Result<(), Board> {
        self.stall.through("finish", self.store.finish(unit)).await
    }

    async fn receipt(
        &self,
        unit: S::Unit,
        actor: ActorId,
        key: &CommandKey,
    ) -> Result<(S::Unit, Option<KeptReceipt>), Board> {
        let acting = self.store.receipt(unit, actor, key);
        self.stall.through("receipt", acting).await
    }

    async fn lock_board(
        &self,
        unit: S::Unit,
        board: &BoardId,
    ) -> Result<(S::Unit, NonZeroU32), Board> {
        let acting = self.store.lock_board(unit, board);
        self.stall.through("lock_board", acting).await
    }

    async fn lock(&self, unit: S::Unit, card: CardId) -> Result<(S::Unit, Option<Read>), Board> {
        let acting = self.store.lock(unit, card);
        self.stall.through("lock", acting).await
    }

    async fn lock_if_free(&self, unit: S::Unit, card: CardId) -> Result<Locking<S::Unit>, Board> {
        let acting = self.store.lock_if_free(unit, card);
        self.stall.through("lock_if_free", acting).await
    }

    async fn lines(&self, unit: S::Unit, card: CardId) -> Result<(S::Unit, Vec<Entry>), Board> {
        let acting = self.store.lines(unit, card);
        self.stall.through("lines", acting).await
    }

    async fn turn_begun(&self, unit: S::Unit) -> Result<(S::Unit, bool), Board> {
        let acting = self.store.turn_begun(unit);
        self.stall.through("turn_begun", acting).await
    }

    async fn now(&self, unit: S::Unit) -> Result<(S::Unit, Time), Board> {
        self.stall.through("now", self.store.now(unit)).await
    }

    async fn facts(&self, unit: S::Unit, wanted: &Wanted) -> Result<(S::Unit, Facts), Board> {
        let acting = self.store.facts(unit, wanted);
        self.stall.through("facts", acting).await
    }

    async fn append(&self, unit: S::Unit, lines: &[Line]) -> Result<(S::Unit, Vec<Entry>), Board> {
        let acting = self.store.append(unit, lines);
        self.stall.through("append", acting).await
    }

    async fn keep_receipt(
        &self,
        unit: S::Unit,
        actor: ActorId,
        key: &CommandKey,
        card: CardId,
        command: &Command,
        receipt: &Receipt,
    ) -> Result<S::Unit, Board> {
        let acting = self
            .store
            .keep_receipt(unit, actor, key, card, command, receipt);
        self.stall.through("keep_receipt", acting).await
    }

    async fn lock_policy(&self, unit: S::Unit) -> Result<S::Unit, Board> {
        let acting = self.store.lock_policy(unit);
        self.stall.through("lock_policy", acting).await
    }

    async fn keep_policy(
        &self,
        unit: S::Unit,
        files: &BTreeMap<String, String>,
    ) -> Result<(S::Unit, PolicyNumber), Board> {
        let acting = self.store.keep_policy(unit, files);
        self.stall.through("keep_policy", acting).await
    }

    async fn policy(&self, unit: S::Unit) -> Result<(S::Unit, Option<KeptPolicy>), Board> {
        self.stall.through("policy", self.store.policy(unit)).await
    }

    async fn policy_and_object(
        &self,
        unit: S::Unit,
        collection: &str,
        id: &Id,
    ) -> Result<(S::Unit, Option<PolicyAndObject>), Board> {
        let acting = self.store.policy_and_object(unit, collection, id);
        self.stall.through("policy_and_object", acting).await
    }

    async fn policy_and_objects(
        &self,
        unit: S::Unit,
        collection: &str,
    ) -> Result<(S::Unit, Option<PolicyAndObjects>), Board> {
        let acting = self.store.policy_and_objects(unit, collection);
        self.stall.through("policy_and_objects", acting).await
    }

    async fn keep_object(
        &self,
        unit: S::Unit,
        collection: &str,
        id: &Id,
        object: &KeptObject,
    ) -> Result<S::Unit, Board> {
        let acting = self.store.keep_object(unit, collection, id, object);
        self.stall.through("keep_object", acting).await
    }

    async fn begin_on(&self, named: &CardNamed) -> Result<(S::Unit, Option<WithLines>), Board> {
        let acting = self.store.begin_on(named);
        self.stall.through("begin_on", acting).await
    }

    async fn read_card(&self, card: CardId) -> Result<Option<Read>, Board> {
        let acting = self.store.read_card(card);
        self.stall.through("read_card", acting).await
    }

    async fn read_numbered(
        &self,
        board: &BoardId,
        number: NonZeroU32,
    ) -> Result<Option<Read>, Board> {
        let acting = self.store.read_numbered(board, number);
        self.stall.through("read_numbered", acting).await
    }

    async fn linked(&self, address: &str) -> Result<Vec<CardId>, Board> {
        let acting = self.store.linked(address);
        self.stall.through("linked", acting).await
    }

    async fn listed(
        &self,
        reader: &ListReader,
        filter: &CardFilter,
        after: Option<Seq>,
        limit: NonZeroU16,
    ) -> Result<ListedCards, Board> {
        let acting = self.store.listed(reader, filter, after, limit);
        self.stall.through("listed", acting).await
    }

    async fn asks(
        &self,
        reader: &ListReader,
        card: Option<CardId>,
        after: Option<Seq>,
        limit: NonZeroU16,
    ) -> Result<ListedAsks, Board> {
        let acting = self.store.asks(reader, card, after, limit);
        self.stall.through("asks", acting).await
    }

    async fn follow(&self, after: Option<Seq>, limit: NonZeroU16) -> Result<Followed, Board> {
        let acting = self.store.follow(after, limit);
        self.stall.through("follow", acting).await
    }

    async fn page(
        &self,
        after: Option<Seq>,
        card: Option<CardId>,
        limit: NonZeroU16,
    ) -> Result<Vec<Paged>, Board> {
        let acting = self.store.page(after, card, limit);
        self.stall.through("page", acting).await
    }

    async fn chained(&self, after: Option<Seq>, limit: NonZeroU16) -> Result<Chained, Board> {
        let acting = self.store.chained(after, limit);
        self.stall.through("chained", acting).await
    }

    async fn replay(&self) -> Result<Replay, Board> {
        self.stall.through("replay", self.store.replay()).await
    }
}

impl<S: board_ports::Inbox> board_ports::Inbox for Stalled<S> {
    async fn keep_arrivals(&self, unit: S::Unit, arrivals: &[Arrival]) -> Result<S::Unit, Board> {
        let acting = self.store.keep_arrivals(unit, arrivals);
        self.stall.through("keep_arrivals", acting).await
    }

    async fn next_arrival(
        &self,
        unit: S::Unit,
        past: Option<ArrivalNumber>,
    ) -> Result<(S::Unit, Option<KeptArrival>), Board> {
        let acting = self.store.next_arrival(unit, past);
        self.stall.through("next_arrival", acting).await
    }

    async fn take_arrival(&self, unit: S::Unit, number: ArrivalNumber) -> Result<S::Unit, Board> {
        let acting = self.store.take_arrival(unit, number);
        self.stall.through("take_arrival", acting).await
    }
}

impl<S: flow_ports::Attempts> flow_ports::Attempts for Stalled<S> {
    type Unit = S::Unit;

    async fn lock_attempts(
        &self,
        unit: S::Unit,
        card: CardId,
    ) -> Result<(S::Unit, Vec<KeptAttempt>), Flow> {
        let acting = self.store.lock_attempts(unit, card);
        self.stall.through("lock_attempts", acting).await
    }

    async fn offer_to(&self, unit: S::Unit) -> Result<(S::Unit, OfferTo), Flow> {
        let acting = self.store.offer_to(unit);
        self.stall.through("offer_to", acting).await
    }

    async fn pause_line(&self, unit: S::Unit) -> Result<(S::Unit, Option<Seq>), Flow> {
        let acting = self.store.pause_line(unit);
        self.stall.through("pause_line", acting).await
    }

    async fn keep_offer(
        &self,
        unit: S::Unit,
        order: &WorkOrder,
        at: Time,
        queued: Queued,
    ) -> Result<Option<S::Unit>, Flow> {
        let acting = self.store.keep_offer(unit, order, at, queued);
        self.stall.through("keep_offer", acting).await
    }

    async fn keep_priority(
        &self,
        unit: S::Unit,
        attempt: AttemptRef,
        priority: Priority,
    ) -> Result<S::Unit, Flow> {
        let acting = self.store.keep_priority(unit, attempt, priority);
        self.stall.through("keep_priority", acting).await
    }

    async fn offer_of(
        &self,
        unit: S::Unit,
        card: CardId,
    ) -> Result<(S::Unit, Option<KeptOffer>), Flow> {
        let acting = self.store.offer_of(unit, card);
        self.stall.through("offer_of", acting).await
    }

    async fn unsigned(&self, unit: S::Unit) -> Result<(S::Unit, Vec<CardId>), Flow> {
        let acting = self.store.unsigned(unit);
        self.stall.through("unsigned", acting).await
    }

    async fn keep_signature(
        &self,
        unit: S::Unit,
        attempt: AttemptRef,
        signed: &SignedOrder,
    ) -> Result<S::Unit, Flow> {
        let acting = self.store.keep_signature(unit, attempt, signed);
        self.stall.through("keep_signature", acting).await
    }

    async fn remove_offer(
        &self,
        unit: S::Unit,
        card: CardId,
        turn: TurnNumber,
    ) -> Result<S::Unit, Flow> {
        let acting = self.store.remove_offer(unit, card, turn);
        self.stall.through("remove_offer", acting).await
    }

    async fn remove_gone(&self, unit: S::Unit, attempt: AttemptRef) -> Result<S::Unit, Flow> {
        let acting = self.store.remove_gone(unit, attempt);
        self.stall.through("remove_gone", acting).await
    }

    async fn keep_stopped(
        &self,
        unit: S::Unit,
        card: CardId,
        turn: TurnNumber,
        since: Time,
    ) -> Result<S::Unit, Flow> {
        let acting = self.store.keep_stopped(unit, card, turn, since);
        self.stall.through("keep_stopped", acting).await
    }

    async fn keep_lapsed(
        &self,
        unit: S::Unit,
        card: CardId,
        turn: TurnNumber,
        since: Time,
    ) -> Result<S::Unit, Flow> {
        let acting = self.store.keep_lapsed(unit, card, turn, since);
        self.stall.through("keep_lapsed", acting).await
    }
}
