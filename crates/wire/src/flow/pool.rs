// SPDX-License-Identifier: Apache-2.0
//! A pool's four calls, which its runner (of a pool) makes: what each takes, and what each answers.
//!
//! Every call names its runner (of a pool), and the release and the build that it runs, so that the program can answer one outside the releases that it takes. Every message about an attempt names its card, its turn and its attempt, since a turn's number is counted for its card and an attempt's for its turn: so two cards whose turns bear the same numbers are never taken for one another.

use std::fmt::{self, Debug, Formatter};
use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use crate::Open;
use crate::access::Kind;
use crate::board::{CardId, Seconds, name};
use crate::flow::{AttemptNumber, TurnNumber, WorkOrder};
use crate::sample::Sample;

name!(
    /// A runner (of a pool), by the id that it gives itself.
    RunnerId,
    "runner's id"
);

name!(
    /// A release of the program, by its version: `1.2.3`.
    Version,
    "version"
);

name!(
    /// One build of a release, by the id that its build gave it.
    Build,
    "build"
);

/// An attempt, by its card, its turn and its number.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
pub struct AttemptRef {
    /// Its card.
    pub card: CardId,
    /// Its turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
}

/// What `register` takes: a runner (of a pool) that becomes its pool's active one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Register {
    /// The runner (of a pool).
    pub runner: RunnerId,
    /// The release that it runs.
    pub version: Version,
    /// The build of that release.
    pub build: Build,
}

/// What `claim` takes: the attempts that a pool holds, and a wait for new claims.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Claim {
    /// The runner (of a pool).
    pub runner: RunnerId,
    /// The release that it runs.
    pub version: Version,
    /// The build of that release.
    pub build: Build,
    /// Every attempt whose Job the pool holds, by the Jobs' labels. Absent where the runner (of a pool) could not read them all, and then nothing is judged from the call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jobs: Option<Vec<AttemptRef>>,
    /// How long the call may wait for a claim, in whole seconds.
    pub wait_s: Seconds,
}

/// What `return` takes: an attempt that a runner (of a pool) hands back, and what took it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Return {
    /// The runner (of a pool).
    pub runner: RunnerId,
    /// The release that it runs.
    pub version: Version,
    /// The build of that release.
    pub build: Build,
    /// The attempt's card.
    pub card: CardId,
    /// Its turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
    /// What took it.
    pub how: ReturnedLoss,
}

/// What took an attempt that its runner (of a pool) returns, of what only the runner knows, a closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReturnedLoss {
    /// Its Job never began to run.
    NeverStarted,
    /// It ran, and crashed.
    Crashed,
    /// The cluster took its pod away, by a disruption that the pod's own condition names.
    Preempted,
    /// It could not reach the program.
    Unreachable,
}

/// What `retire` takes: a runner (of a pool) that stops calling.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Retire {
    /// The runner (of a pool).
    pub runner: RunnerId,
    /// The release that it runs.
    pub version: Version,
    /// The build of that release.
    pub build: Build,
}

/// What `register` and `retire` answer, and `return` where its runner (of a pool) is its pool's active one: that the call was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("not" = { "required": ["retire"] }))]
pub struct Done {}

/// What `claim` answers: what its pool is handed, or, to a runner (of a pool) that is not its pool's active one, to retire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Claimed {
    /// The caller is its pool's active runner (of a pool).
    Claims(Claims),
    /// The caller is not, and the call changed nothing.
    NotActive(NotActive),
}

/// What `return` answers: that it was taken, or, to a runner (of a pool) that is not its pool's active one, to retire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Returned {
    /// The caller is not its pool's active runner (of a pool), and the call changed nothing.
    NotActive(NotActive),
    /// The return was taken.
    Done(Done),
}

/// What a pool's active runner (of a pool) is handed by a `claim`. It removes the Jobs of `stopped` and `lapsed` first, then starts those of `claims`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Claims {
    /// The attempts that the pool claimed by this call, each to start as a Job.
    pub claims: Vec<HandedClaim>,
    /// The attempts that the program stopped, whose Jobs the pool removes.
    pub stopped: Vec<AttemptRef>,
    /// The attempts whose claims lapsed, whose Jobs the pool removes.
    pub lapsed: Vec<AttemptRef>,
}

/// An attempt that a pool claimed, with what its Job starts from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HandedClaim {
    /// Its card.
    pub card: CardId,
    /// Its turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
    /// The kind of its turn's session.
    pub kind: Open<Kind>,
    /// The token by which the attempt's host calls the program.
    pub attempt_token: AttemptToken,
    /// The attempt's work order, as the engine stored it.
    pub work_order: WorkOrder,
}

/// The token that a claim hands an attempt's host, as it is written.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct AttemptToken(#[schemars(length(min = 1))] String);

impl Debug for AttemptToken {
    /// Writes that it is an attempt token, and never the token.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("AttemptToken(…)")
    }
}

/// What a call answers a runner (of a pool) that is not its pool's active one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NotActive {
    /// Always true: the runner (of a pool) is to retire.
    #[serde(deserialize_with = "only_true")]
    #[schemars(extend("const" = true))]
    retire: bool,
}

/// Reads `retire`, which is true alone.
fn only_true<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    if bool::deserialize(deserializer)? {
        Ok(true)
    } else {
        Err(serde::de::Error::custom("`retire` is true alone"))
    }
}

/// The samples' runner (of a pool), release and build.
fn caller() -> (RunnerId, Version, Build) {
    (
        RunnerId::named("runner-7f9c"),
        Version::named("1.2.3"),
        Build::named("1a2b3c4"),
    )
}

/// The samples' attempt: the first of card 1's first turn.
fn first() -> AttemptRef {
    AttemptRef {
        card: CardId::numbered(1),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    }
}

impl Sample for Register {
    fn samples() -> Vec<Self> {
        let (runner, version, build) = caller();
        vec![Self {
            runner,
            version,
            build,
        }]
    }
}

impl Sample for Claim {
    /// Returns a call that lists one Job, and one that could not read its pool's Jobs.
    fn samples() -> Vec<Self> {
        let (runner, version, build) = caller();
        let wait_s = Seconds::new(NonZeroU32::new(30).unwrap_or(NonZeroU32::MIN));
        vec![
            Self {
                runner: runner.clone(),
                version: version.clone(),
                build: build.clone(),
                jobs: Some(vec![first()]),
                wait_s,
            },
            Self {
                runner,
                version,
                build,
                jobs: None,
                wait_s,
            },
        ]
    }
}

impl Sample for Return {
    fn samples() -> Vec<Self> {
        let (runner, version, build) = caller();
        let AttemptRef {
            card,
            turn,
            attempt,
        } = first();
        vec![Self {
            runner,
            version,
            build,
            card,
            turn,
            attempt,
            how: ReturnedLoss::Preempted,
        }]
    }
}

impl Sample for Retire {
    fn samples() -> Vec<Self> {
        let (runner, version, build) = caller();
        vec![Self {
            runner,
            version,
            build,
        }]
    }
}

impl Sample for Done {
    fn samples() -> Vec<Self> {
        vec![Self {}]
    }
}

impl Sample for Claimed {
    /// Returns an answer that hands each work order of the samples, stops card 2's first attempt and finds card 3's lapsed; an answer that hands nothing; and the answer to a runner (of a pool) that is not its pool's active one.
    fn samples() -> Vec<Self> {
        let claims = WorkOrder::samples()
            .into_iter()
            .map(|work_order| HandedClaim {
                card: work_order.card,
                turn: work_order.turn,
                attempt: work_order.attempt,
                kind: work_order.kind.clone(),
                attempt_token: AttemptToken("an-attempt-token".to_owned()),
                work_order,
            })
            .collect();
        let of = |card| AttemptRef {
            card: CardId::numbered(card),
            ..first()
        };
        vec![
            Self::Claims(Claims {
                claims,
                stopped: vec![of(2)],
                lapsed: vec![of(3)],
            }),
            Self::Claims(Claims {
                claims: Vec::new(),
                stopped: Vec::new(),
                lapsed: Vec::new(),
            }),
            Self::NotActive(NotActive { retire: true }),
        ]
    }
}

impl Sample for Returned {
    fn samples() -> Vec<Self> {
        vec![
            Self::NotActive(NotActive { retire: true }),
            Self::Done(Done {}),
        ]
    }
}
