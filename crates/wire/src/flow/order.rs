// SPDX-License-Identifier: Apache-2.0
//! The work order: what a claim hands a runner (of a pool) for one attempt, which the engine stores whole at the offer and the turn's host asks for again when it restarts.
//!
//! Its `v` says its shape, and a reader refuses an order of a shape that it does not know rather than guess at it. It names no address, no bucket and no secret: a runner (of a pool) gives each Job what its own chart set.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::access::{Kind, OrganisationId};
use crate::board::CardId;
use crate::flow::{AttemptNumber, Occasion, SessionNumber, TurnNumber};
use crate::landing::{BranchName, RepositoryName};
use crate::object::Id;
use crate::sample::Sample;
use crate::{Code, Open, Refusal, Time};

/// What a claim hands a runner (of a pool) for one attempt of a turn: what to run, where, for how long, and as what.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WorkOrder {
    /// The shape of the order.
    pub v: OrderVersion,
    /// The organisation whose card it is.
    pub org: OrganisationId,
    /// The pool that the order is for, by its id.
    pub pool: Id,
    /// The card.
    pub card: CardId,
    /// The turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
    /// The kind of the turn's session.
    pub kind: Open<Kind>,
    /// Why the turn began, as its start says.
    pub why: Open<Occasion>,
    /// The session that the turn runs in.
    pub session: OrderSession,
    /// The repositories to clone, in the order of the policy. Empty where the turn clones none.
    pub repositories: Vec<OrderRepository>,
    /// How the turn runs, as the runner (of a tag) of its card's tags says.
    pub runner: TagRunner,
    /// What the attempt may take.
    pub limits: Limits,
    /// The platform's sentence for why the turn begins, never a person's words.
    pub opening: String,
    /// The time after which no runner (of a pool) starts a Job from the order.
    pub not_after: Time,
    /// The engine's signature over the rest of the order.
    pub signature: Signature,
}

/// The shape of a work order, from 1: this program writes and reads 1, and refuses any other.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(try_from = "u16")]
pub struct OrderVersion(#[schemars(range(min = 1, max = 1))] u16);

impl TryFrom<u16> for OrderVersion {
    type Error = Refusal;

    /// Reads the shape of a work order, and refuses any that this program does not know, which it would only guess at.
    fn try_from(v: u16) -> Result<Self, Refusal> {
        if v != 1 {
            return Err(Refusal::new(
                Code::Invalid,
                &format!(
                    "A work order of the shape {v} is not one that this program knows: it reads the shape 1."
                ),
            ));
        }
        Ok(Self(v))
    }
}

/// The session that a work order's turn runs in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OrderSession {
    /// Its number on the card.
    pub number: SessionNumber,
    /// How its conversation starts.
    pub start: Start,
    /// The earlier attempt whose saved conversation and work the turn goes on from. Absent where it goes on from none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<EarlierAttempt>,
}

/// How a session's conversation starts in a turn, a closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Start {
    /// A conversation of its own, from nothing.
    New,
    /// The conversation of an earlier attempt, going on.
    Resume,
    /// A copy of the conversation of an earlier attempt, which goes on apart from it.
    Fork,
}

/// An earlier attempt of the same card, by its turn and its attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EarlierAttempt {
    /// Its turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
}

/// A repository that a work order's turn clones.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OrderRepository {
    /// Its name.
    pub name: RepositoryName,
    /// The branch that the turn's work starts from.
    pub base: BranchName,
    /// The branch that the turn's work goes on.
    pub branch: BranchName,
    /// Whether the turn may push to it.
    pub write: bool,
}

/// How a work order's turn runs: the runner (of a tag) of its card's tags.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TagRunner {
    /// The model. Absent where the organisation's holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The model to take when the first is overloaded. Absent where there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
    /// How hard the model works. Absent where the organisation's word holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    /// How many steps the turn may take. Absent where the organisation's limit holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<NonZeroU32>,
    /// Whether the turn runs on the fake model, which costs nothing.
    pub fake: bool,
}

/// What a work order's attempt may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Limits {
    /// What is left of the turn's time, in whole minutes, which the runner (of a pool) counts from the claim: no time of day is known at the offer, before any claim.
    pub minutes: NonZeroU32,
}

/// The engine's signature over a work order, as its signer writes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Signature(#[schemars(length(min = 1))] String);

impl Sample for WorkOrder {
    /// Returns the first attempt of a card's first turn, a build that starts a new conversation and clones one repository; and the second attempt of its third, an investigation that goes on from the second turn's first attempt, clones none, and runs on the fake model.
    fn samples() -> Vec<Self> {
        let n = |n| NonZeroU32::new(n).unwrap_or(NonZeroU32::MIN);
        let org = OrganisationId::try_from("acme".to_owned()).ok();
        let pool = Id::named("default");
        let first = org.clone().map(|org| Self {
            v: OrderVersion(1),
            org,
            pool: pool.clone(),
            card: CardId::numbered(1),
            turn: TurnNumber::FIRST,
            attempt: AttemptNumber::FIRST,
            kind: Kind::Build.into(),
            why: Occasion::First.into(),
            session: OrderSession {
                number: SessionNumber::new(n(1)),
                start: Start::New,
                from: None,
            },
            repositories: vec![OrderRepository {
                name: RepositoryName::named("acme/core"),
                base: BranchName::named("main"),
                branch: BranchName::named("fo/the-change"),
                write: true,
            }],
            runner: TagRunner {
                model: Some("a-model".to_owned()),
                fallback: Some("another-model".to_owned()),
                effort: Some("high".to_owned()),
                steps: Some(n(200)),
                fake: false,
            },
            limits: Limits { minutes: n(240) },
            opening: "The card was accepted, and its build begins.".to_owned(),
            not_after: Time::sample(),
            signature: Signature("a-signature".to_owned()),
        });
        let later = org.map(|org| Self {
            v: OrderVersion(1),
            org,
            pool,
            card: CardId::numbered(2),
            turn: TurnNumber::new(n(3)),
            attempt: AttemptNumber::FIRST.next(),
            kind: Kind::Investigate.into(),
            why: Open::Unknown("newer".into()),
            session: OrderSession {
                number: SessionNumber::new(n(2)),
                start: Start::Resume,
                from: Some(EarlierAttempt {
                    turn: TurnNumber::new(n(2)),
                    attempt: AttemptNumber::FIRST,
                }),
            },
            repositories: Vec::new(),
            runner: TagRunner {
                model: None,
                fallback: None,
                effort: None,
                steps: None,
                fake: true,
            },
            limits: Limits { minutes: n(1) },
            opening: "News came on the card.".to_owned(),
            not_after: Time::sample(),
            signature: Signature("another-signature".to_owned()),
        });
        [first, later].into_iter().flatten().collect()
    }
}
