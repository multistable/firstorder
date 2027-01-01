// SPDX-License-Identifier: Apache-2.0
//! The flow's part of the stores of an engine that stops at a call: the store of one organisation, that of its effects, the cell's, and what gives the engine its parts in one organisation.

use std::num::{NonZeroU16, NonZeroU64};

use access_infrastructure::PostgresStore as AccessStore;
use board_infrastructure::PostgresStore as BoardStore;
use flow_application::{
    EffectId, EffectKey, EngineParts, Failure, KeptEffect, Lease, LeaseNumber, Organisations,
    Place, Taken,
};
use flow_infrastructure::{PostgresAttempts, PostgresEffects, PostgresStore as FlowStore};
use flow_ports::Failure as Flow;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{CardId, Seq};

use super::super::Within;
use super::Stalled;
use crate::engine::offers::EngineKey;

impl<S: flow_ports::Store> flow_ports::Store for Stalled<S> {
    type Unit = S::Unit;

    async fn taken(&self, unit: S::Unit) -> Result<(S::Unit, Option<Taken>), Flow> {
        self.stall.through("taken", self.store.taken(unit)).await
    }

    async fn take_to(&self, unit: S::Unit, last: Taken) -> Result<S::Unit, Flow> {
        let acting = self.store.take_to(unit, last);
        self.stall.through("take_to", acting).await
    }

    async fn count_failure(
        &self,
        unit: S::Unit,
        arrival: NonZeroU64,
    ) -> Result<(S::Unit, u32), Flow> {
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

    async fn make_due(&self, unit: S::Unit, cards: &[CardId], at: Time) -> Result<S::Unit, Flow> {
        let acting = self.store.make_due(unit, cards, at);
        self.stall.through("make_due", acting).await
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

    async fn await_pool(
        &self,
        unit: S::Unit,
        card: CardId,
        at: Time,
        due: Option<Time>,
    ) -> Result<S::Unit, Flow> {
        let acting = self.store.await_pool(unit, card, at, due);
        self.stall.through("await_pool", acting).await
    }

    async fn await_resume(&self, unit: S::Unit, card: CardId, at: Time) -> Result<S::Unit, Flow> {
        let acting = self.store.await_resume(unit, card, at);
        self.stall.through("await_resume", acting).await
    }

    async fn make_attempted_due(&self, unit: S::Unit, at: Time) -> Result<S::Unit, Flow> {
        let acting = self.store.make_attempted_due(unit, at);
        self.stall.through("make_attempted_due", acting).await
    }

    async fn make_resumed_due(&self, unit: S::Unit, at: Time) -> Result<S::Unit, Flow> {
        let acting = self.store.make_resumed_due(unit, at);
        self.stall.through("make_resumed_due", acting).await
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

impl<S: flow_ports::Effects> flow_ports::Effects for Stalled<S> {
    type Unit = S::Unit;

    async fn effect(
        &self,
        unit: S::Unit,
        id: EffectId,
    ) -> Result<(S::Unit, Option<KeptEffect>), Flow> {
        let acting = self.store.effect(unit, id);
        self.stall.through("effect", acting).await
    }

    async fn lock_effect(
        &self,
        unit: S::Unit,
        key: EffectKey,
    ) -> Result<(S::Unit, Option<KeptEffect>), Flow> {
        let acting = self.store.lock_effect(unit, key);
        self.stall.through("lock_effect", acting).await
    }

    async fn owe(&self, unit: S::Unit, key: EffectKey, at: Time) -> Result<S::Unit, Flow> {
        let acting = self.store.owe(unit, key, at);
        self.stall.through("owe", acting).await
    }

    async fn keep_effect(&self, unit: S::Unit, effect: &KeptEffect) -> Result<S::Unit, Flow> {
        let acting = self.store.keep_effect(unit, effect);
        self.stall.through("keep_effect", acting).await
    }

    async fn remove_effect(&self, unit: S::Unit, effect: &KeptEffect) -> Result<S::Unit, Flow> {
        let acting = self.store.remove_effect(unit, effect);
        self.stall.through("remove_effect", acting).await
    }

    async fn due_effects(
        &self,
        at: Time,
        rest: Option<Time>,
        limit: NonZeroU16,
    ) -> Result<Vec<KeptEffect>, Flow> {
        let acting = self.store.due_effects(at, rest, limit);
        self.stall.through("due_effects", acting).await
    }
}

impl<S: flow_ports::Cell> flow_ports::Cell for Stalled<S> {
    async fn claim(&self) -> Result<Option<Lease>, Flow> {
        self.stall.through("claim", self.store.claim()).await
    }

    async fn renew(&self, number: LeaseNumber, failed_beats: u32) -> Result<Option<Time>, Flow> {
        let acting = self.store.renew(number, failed_beats);
        self.stall.through("renew", acting).await
    }

    async fn give_back(&self, number: LeaseNumber) -> Result<(), Flow> {
        let acting = self.store.give_back(number);
        self.stall.through("give_back", acting).await
    }

    async fn places(&self) -> Result<Vec<(OrganisationId, Place)>, Flow> {
        self.stall.through("places", self.store.places()).await
    }

    async fn organisations_due(&self, rest: Option<Time>) -> Result<Vec<OrganisationId>, Flow> {
        let acting = self.store.organisations_due(rest);
        self.stall.through("organisations_due", acting).await
    }
}

impl Organisations for Stalled<Within<'_>> {
    type Parts = EngineParts<
        Stalled<BoardStore>,
        Stalled<FlowStore>,
        Stalled<PostgresAttempts>,
        Stalled<PostgresEffects>,
        AccessStore,
        EngineKey,
    >;

    /// The parts are given by one call of the stall, `parts`, whatever they read and keep of the platform's actor; the board's store, the flow's and those of the attempts and of the effects among them are wrapped.
    async fn parts(&self, organisation: &OrganisationId) -> Result<Self::Parts, Failure> {
        let acting = self.store.parts(organisation);
        let parts = self.stall.through("parts", acting).await?;
        Ok(EngineParts {
            board: self.stall.over(parts.board),
            flow: self.stall.over(parts.flow),
            attempts: self.stall.over(parts.attempts),
            effects: self.stall.over(parts.effects),
            access: parts.access,
            landing: parts.landing,
            exchange: parts.exchange,
            signatures: parts.signatures,
            organisation: parts.organisation,
            actor: parts.actor,
        })
    }
}
