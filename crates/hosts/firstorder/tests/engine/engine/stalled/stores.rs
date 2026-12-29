// SPDX-License-Identifier: Apache-2.0
//! The stores of an engine that stops at a call: each passes every call to the real one, and the calls of all of them are counted by one stall, which has the engine wait at the call that the test named.
//!
//! Four stores are wrapped, the board's, the flow's, that of the attempts and the flow's cell, and so is what gives the engine its parts in one organisation. Access's store and the board's cell are not: a beat calls each once, for a read, and the instants before that read and after it are those of the wrapped calls that come before it and after it.

use std::collections::BTreeMap;
use std::future::Future;
use std::num::{NonZeroU16, NonZeroU32};
use std::sync::{Arc, Mutex};

use access_infrastructure::PostgresStore as AccessStore;
use board_application::Read;
use board_infrastructure::PostgresStore as BoardStore;
use board_ports::{
    Arrival, ArrivalNumber, Chained, Facts, Failure as Board, Followed, KeptArrival, KeptObject,
    KeptPolicy, KeptReceipt, Line, Locking, Paged, PolicyAndObject, Replay, Wanted,
};
use flow_application::{
    EngineParts, Failure, KeptAttempt, Lease, LeaseNumber, OfferTo, Organisations, Place, Taken,
};
use flow_infrastructure::{PostgresAttempts, PostgresStore as FlowStore};
use flow_ports::Failure as Flow;
use tokio::sync::Notify;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{ActorId, BoardId, CardId, Command, CommandKey, PolicyNumber, Receipt, Seq};
use wire::flow::{AttemptRef, TurnNumber, WorkOrder};
use wire::log::Entry;
use wire::object::Id;

use super::Within;

/// Where an engine stops, among the calls that it makes of its stores in one beat, counted across them all.
#[derive(Clone, Copy, Debug)]
pub(super) enum Stop {
    /// Nowhere: the beat runs to its end.
    Nowhere,
    /// After the call of this number, from 1: the store has acted, and the engine has not heard.
    After(usize),
    /// Before the last of these calls, where the engine makes them one after another: the store has not acted.
    Before(&'static [&'static str]),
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

    async fn keep_offer(
        &self,
        unit: S::Unit,
        order: &WorkOrder,
        at: Time,
    ) -> Result<Option<S::Unit>, Flow> {
        let acting = self.store.keep_offer(unit, order, at);
        self.stall.through("keep_offer", acting).await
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

impl<S: flow_ports::Store> flow_ports::Store for Stalled<S> {
    type Unit = S::Unit;

    async fn taken(&self, unit: S::Unit) -> Result<(S::Unit, Option<Taken>), Flow> {
        self.stall.through("taken", self.store.taken(unit)).await
    }

    async fn take_to(&self, unit: S::Unit, last: Taken) -> Result<S::Unit, Flow> {
        let acting = self.store.take_to(unit, last);
        self.stall.through("take_to", acting).await
    }

    async fn count_failure(&self, unit: S::Unit, arrival: Taken) -> Result<(S::Unit, u32), Flow> {
        let acting = self.store.count_failure(unit, arrival);
        self.stall.through("count_failure", acting).await
    }

    async fn fence(&self, unit: S::Unit, number: LeaseNumber) -> Result<S::Unit, Flow> {
        let acting = self.store.fence(unit, number);
        self.stall.through("fence", acting).await
    }

    async fn make_place(&self, unit: S::Unit) -> Result<S::Unit, Flow> {
        let acting = self.store.make_place(unit);
        self.stall.through("make_place", acting).await
    }

    async fn place(&self, unit: S::Unit) -> Result<(S::Unit, Option<Seq>), Flow> {
        self.stall.through("place", self.store.place(unit)).await
    }

    async fn mark_due(
        &self,
        unit: S::Unit,
        cards: &[CardId],
        at: Time,
        through: Seq,
    ) -> Result<S::Unit, Flow> {
        let acting = self.store.mark_due(unit, cards, at, through);
        self.stall.through("mark_due", acting).await
    }

    async fn due_at(&self, unit: S::Unit, card: CardId) -> Result<(S::Unit, Option<Time>), Flow> {
        let acting = self.store.due_at(unit, card);
        self.stall.through("due_at", acting).await
    }

    async fn keep_due(
        &self,
        unit: S::Unit,
        card: CardId,
        due: Option<Time>,
    ) -> Result<S::Unit, Flow> {
        let acting = self.store.keep_due(unit, card, due);
        self.stall.through("keep_due", acting).await
    }

    async fn failing_since(
        &self,
        unit: S::Unit,
        card: CardId,
    ) -> Result<(S::Unit, Option<Time>), Flow> {
        let acting = self.store.failing_since(unit, card);
        self.stall.through("failing_since", acting).await
    }

    async fn keep_failing(
        &self,
        unit: S::Unit,
        card: CardId,
        since: Time,
        due: Time,
    ) -> Result<S::Unit, Flow> {
        let acting = self.store.keep_failing(unit, card, since, due);
        self.stall.through("keep_failing", acting).await
    }

    async fn due(&self, at: Time, limit: NonZeroU16) -> Result<Vec<CardId>, Flow> {
        self.stall.through("due", self.store.due(at, limit)).await
    }
}

impl<S: flow_ports::Cell> flow_ports::Cell for Stalled<S> {
    async fn claim(&self) -> Result<Option<Lease>, Flow> {
        self.stall.through("claim", self.store.claim()).await
    }

    async fn renew(&self, number: LeaseNumber) -> Result<Option<Time>, Flow> {
        self.stall.through("renew", self.store.renew(number)).await
    }

    async fn give_back(&self, number: LeaseNumber) -> Result<(), Flow> {
        let acting = self.store.give_back(number);
        self.stall.through("give_back", acting).await
    }

    async fn places(&self) -> Result<Vec<(OrganisationId, Place)>, Flow> {
        self.stall.through("places", self.store.places()).await
    }

    async fn organisations_due(&self) -> Result<Vec<OrganisationId>, Flow> {
        let acting = self.store.organisations_due();
        self.stall.through("organisations_due", acting).await
    }
}

impl Organisations for Stalled<Within<'_>> {
    type Parts = EngineParts<
        Stalled<BoardStore>,
        Stalled<FlowStore>,
        Stalled<PostgresAttempts>,
        AccessStore,
    >;

    /// The parts are given by one call of the stall, `parts`, whatever they read and keep of the platform's actor; the board's store, the flow's and that of the attempts among them are wrapped.
    async fn parts(&self, organisation: &OrganisationId) -> Result<Self::Parts, Failure> {
        let acting = self.store.parts(organisation);
        let parts = self.stall.through("parts", acting).await?;
        Ok(EngineParts {
            board: self.stall.over(parts.board),
            flow: self.stall.over(parts.flow),
            attempts: self.stall.over(parts.attempts),
            access: parts.access,
            landing: parts.landing,
            organisation: parts.organisation,
            actor: parts.actor,
        })
    }
}
