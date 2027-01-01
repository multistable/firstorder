// SPDX-License-Identifier: Apache-2.0
//! The work order: what a claim hands a runner (of a pool) for one attempt of a turn.
//!
//! Its `v` says its shape, and a reader refuses an order of a shape that it does not know rather than guess at it. It names no address and no secret: whatever starts the attempt gives it those.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::access::{KeyId, Kind, OrganisationId, Signature};
use crate::board::{CardId, CardKey, Prefix};
use crate::flow::{AttemptNumber, Occasion, SessionNumber, TurnNumber};
use crate::landing::{BranchName, RepositoryName};
use crate::object::Id;
use crate::sample::Sample;
use crate::{Code, Open, Refusal, Time};

/// What a claim hands a runner (of a pool) for one attempt of a turn: what to run, for how long, and as what.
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
    pub limits: OrderLimits,
    /// The platform's sentence for why the turn begins, never a person's words.
    pub opening: String,
    /// The last time at which the attempt may be started from the order.
    pub not_after: Time,
}

/// A work order as its engine signed it: the text that it wrote, and its signature of that text. Whoever holds the public half of the engine's key knows by it that the engine wrote the order, whoever handed it on.
///
/// The three are kept as they came, and nothing is asked of them as they are read, so that an order whose signature is written in a way that its reader does not know costs its own claim alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SignedOrder {
    /// The order as its engine wrote it, the JSON object that `contracts/work-order.json` states, in a text. The signature is of this text's bytes in UTF-8, so a reader reads the order from this text alone, once the signature holds, and never signs or checks a writing of its own.
    pub text: String,
    /// The id of the key that signed it: the SHA-256 of the key's public half, as RFC 7638 has it, in 43 characters of the URL-safe alphabet.
    pub key: String,
    /// The signature, by ECDSA over the curve P-256 with SHA-256: its r and its s, 32 bytes each, in 86 characters of the URL-safe alphabet, unpadded.
    pub signature: String,
}

impl SignedOrder {
    /// Returns the order that `text` writes, whose signature by the key `key` is `signature`.
    #[must_use]
    pub fn new(text: String, key: &KeyId, signature: &Signature) -> Self {
        Self {
            text,
            key: key.as_str().to_owned(),
            signature: signature.written(),
        }
    }

    /// Reads which key signed the text, and the signature; none where either is not written as a key's id or a signature is. It says nothing of whether the signature holds.
    #[must_use]
    pub fn signed_by(&self) -> Option<(KeyId, Signature)> {
        KeyId::read(&self.key).zip(Signature::read(&self.signature))
    }
}

/// The shape of a work order, from 1: this program writes and reads 1, and refuses any other.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(try_from = "u16")]
pub struct OrderVersion(#[schemars(range(min = 1, max = 1))] u16);

impl OrderVersion {
    /// The shape that this program writes.
    pub const WRITTEN: Self = Self(1);
}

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
    pub start: ConversationStart,
    /// The earlier attempt whose saved conversation and work the turn goes on from. Absent where it goes on from none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<EarlierAttempt>,
}

/// How a session's conversation starts in a turn, a closed set: another way to start is another shape of the order, since one who cannot tell how to start must not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConversationStart {
    /// A conversation of its own, from nothing.
    New,
    /// The conversation of an earlier attempt, going on.
    Resume,
    /// A copy of the conversation of an earlier attempt, which goes on apart from it.
    Fork,
}

/// An earlier attempt of the card that a work order names, by its turn and its attempt. Only that order's session refers to one: every other message names an attempt with its card.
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

/// How a work order's turn runs: what the runners (of a tag) of its card's tags come to together. It is not the policy's runner (of a tag), which is one tag's as a person wrote it; and it leaves out that one's `runs_as`, which nothing that starts an attempt reads yet.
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
pub struct OrderLimits {
    /// What was left of the turn's limit when the attempt was offered, in whole minutes.
    pub minutes: NonZeroU32,
}

impl Sample for WorkOrder {
    /// Returns the first attempt of a card's first turn, a build that starts a new conversation and clones one repository; and the second attempt of another card's third, an investigation that goes on from the second turn's first attempt, clones none, and runs on the fake model.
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
                start: ConversationStart::New,
                from: None,
            },
            repositories: vec![OrderRepository {
                name: RepositoryName::named("acme/core"),
                base: BranchName::named("main"),
                branch: BranchName::of_card(&CardKey::of(&Prefix::named("FO"), n(1))),
                write: true,
            }],
            runner: TagRunner {
                model: Some("a-model".to_owned()),
                fallback: Some("another-model".to_owned()),
                effort: Some("high".to_owned()),
                steps: Some(n(200)),
                fake: false,
            },
            limits: OrderLimits { minutes: n(240) },
            opening: "The card was accepted, and its build begins.".to_owned(),
            not_after: Time::sample(),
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
                start: ConversationStart::Resume,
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
            limits: OrderLimits { minutes: n(1) },
            opening: "News came on the card.".to_owned(),
            not_after: Time::sample(),
        });
        [first, later].into_iter().flatten().collect()
    }
}
