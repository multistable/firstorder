// SPDX-License-Identifier: Apache-2.0
//! The four calls of a pool, `register`, `claim`, `return` and `retire`, which its runner (of a pool) makes: what each takes, and what each answers.
//!
//! Every call names its runner (of a pool), and the release and the build that it runs, so that the program can refuse one of a release that it does not take. Every message about an attempt names its card, its turn and its attempt, since a turn's number is counted for its card and an attempt's for its turn: so two cards whose turns bear the same numbers are never taken for one another.
//!
//! An answer hands each work order as it came, [`HandedOrder`], and it is read apart: an order that its reader does not know costs that one claim, and the attempts to stop and the other claims of the same answer are read all the same.

use std::fmt::{self, Debug, Formatter};
use std::iter::{once, repeat};
use std::num::NonZeroU32;

use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::board::{CardId, Seconds, name};
use crate::flow::{AttemptNumber, RunnerId, SignedOrder, TurnNumber, WorkOrder};
use crate::sample::Sample;
use crate::{Code, Grows, Open, Refusal, Time};

name!(
    /// The release of the program that a runner (of a pool) runs, by its version, as `1.2.3`.
    RunnerVersion,
    "runner's version"
);

name!(
    /// The build of its release that a runner (of a pool) runs, by the id that its maker gave it.
    RunnerBuild,
    "runner's build"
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

/// What `register` takes: a runner (of a pool) that asks to be its pool's active one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RegisterCall {
    /// The runner (of a pool).
    pub runner: RunnerId,
    /// The release that it runs.
    pub version: RunnerVersion,
    /// The build of that release.
    pub build: RunnerBuild,
}

/// What `claim` takes: the attempts that a pool holds, and a wait for new claims.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClaimCall {
    /// The runner (of a pool).
    pub runner: RunnerId,
    /// The release that it runs.
    pub version: RunnerVersion,
    /// The build of that release.
    pub build: RunnerBuild,
    /// Every attempt that the pool holds. Absent where the runner (of a pool) could not read them all, and then nothing is judged from the call; empty where it read them all and the pool holds none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempts: Option<Vec<AttemptRef>>,
    /// How long the call may wait for a claim, in whole seconds.
    pub wait_s: Seconds,
}

/// What `return` takes: an attempt that a runner (of a pool) hands back, and what took it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReturnCall {
    /// The runner (of a pool).
    pub runner: RunnerId,
    /// The release that it runs.
    pub version: RunnerVersion,
    /// The build of that release.
    pub build: RunnerBuild,
    /// The attempt's card.
    pub card: CardId,
    /// Its turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
    /// What took it.
    pub how: ReturnedLoss,
    /// Why it never started. Absent where it began to, or where its runner (of a pool) says no reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<Open<WhyNeverStarted>>,
}

/// What took an attempt that its runner (of a pool) returns, of what only that runner knows, a closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReturnedLoss {
    /// It was handed out to run, and never began to.
    NeverStarted,
    /// Where it ran crashed.
    Crashed,
    /// Where it ran was taken back, to make room for other work.
    Preempted,
    /// It gave up, since it could not reach the program.
    Unreachable,
}

/// Why a runner (of a pool) did not start an attempt that it was handed, from a set that may grow. It says why to a person who reads the program's log lines, and decides nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum WhyNeverStarted {
    /// It checks each work order by the engine's key, and the claim came with none that is signed.
    Unsigned,
    /// The signature that came is not one of that work order by the engine's key.
    WrongSignature,
    /// The work order is of no shape that it reads.
    Unreadable,
    /// The work order names another attempt than its claim.
    AnotherAttempt,
    /// The work order names another organisation or another pool than its own.
    AnotherPool,
    /// The last time at which the attempt may be started had passed.
    TooLate,
    /// What runs the pool's attempts could not start it.
    LauncherFailed,
}

impl Grows for WhyNeverStarted {}

/// What `retire` takes: a runner (of a pool) that calls no more.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RetireCall {
    /// The runner (of a pool).
    pub runner: RunnerId,
    /// The release that it runs.
    pub version: RunnerVersion,
    /// The build of that release.
    pub build: RunnerBuild,
}

/// What `claim` answers, a closed set: what the pool is handed, or, to a runner (of a pool) that is not its pool's active one, to retire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum ClaimAnswer {
    /// The caller is its pool's active runner (of a pool).
    Claims(Claims),
    /// The caller is not, and the call changed nothing.
    NotActive(NotActive),
}

/// What `return` answers, a closed set: that it was taken, or, to a runner (of a pool) that is not its pool's active one, to retire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum ReturnAnswer {
    /// The caller is its pool's active runner (of a pool), and the return was taken.
    Acknowledged(Acknowledged),
    /// The caller is not, and the call changed nothing.
    NotActive(NotActive),
}

/// What a pool's active runner (of a pool) is handed by a `claim`. It removes the attempts of `stopped` and `lapsed` first, then starts those of `claims`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Claims {
    /// The attempts that the pool claimed by this call, each to start.
    pub claims: Vec<HandedClaim>,
    /// The attempts that the program stopped, or that the call names and that the program no longer has, each to remove.
    pub stopped: Vec<AttemptRef>,
    /// The attempts whose claims lapsed, each to remove.
    pub lapsed: Vec<AttemptRef>,
}

/// An attempt that a pool claimed, with what it starts from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HandedClaim {
    /// Its card.
    pub card: CardId,
    /// Its turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
    /// The token by which what runs the attempt calls the program.
    pub attempt_token: AttemptToken,
    /// The attempt's work order, as it came.
    pub work_order: HandedOrder,
    /// The same work order as its engine signed it. A runner (of a pool) that holds the public half of the engine's key starts the attempt from this one alone, and never reads the other. Absent where the engine that offered the attempt signed none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed_order: Option<SignedOrder>,
    /// When the claim was handed out, by the program's clock. A turn's first attempt reaches its limit once the minutes of its order's limits are over, counted from then. The limit of a later attempt may come sooner than that count says, since its minutes were what was left of the turn's when it was offered, and so may that of a claim that was handed out before; the answer to a report says so. Nothing signs it, so a runner (of a pool) that checks its orders hands it on to nothing that it starts. Absent from a release that does not say it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claimed: Option<Time>,
}

impl HandedClaim {
    /// Returns the attempt that was claimed.
    #[must_use]
    pub const fn attempt_ref(&self) -> AttemptRef {
        AttemptRef {
            card: self.card,
            turn: self.turn,
            attempt: self.attempt,
        }
    }
}

impl WorkOrder {
    /// Returns the attempt that the order is of.
    #[must_use]
    pub const fn attempt_ref(&self) -> AttemptRef {
        AttemptRef {
            card: self.card,
            turn: self.turn,
            attempt: self.attempt,
        }
    }
}

/// A work order as it came: an object kept whole, every field and their order, with whatever its reader does not know, which an order written again from what was read would lose. Its fields are kept, and not its bytes: a number may be written in another form, as `1.50` is as `1.5`, and one of more digits than the program holds is rounded. So no signature is made of it or checked against it: one is of the text of a [`SignedOrder`], which keeps its bytes. `contracts/work-order.json` states the shape 1, the one known today; an order of another shape is never guessed at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct HandedOrder(Map<String, Value>);

impl HandedOrder {
    /// Reads the order in the shape that this program knows.
    ///
    /// # Errors
    ///
    /// Returns why it is none: another shape, a field missing, or a value that the shape does not take.
    pub fn read(&self) -> Result<WorkOrder, serde_json::Error> {
        WorkOrder::deserialize(&self.0)
    }
}

/// The token that a claim hands for one attempt, or that the answer to a report gives anew, as it is written: any text but the empty one.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String")]
#[schemars(transform = AttemptToken::not_empty)]
pub struct AttemptToken(#[schemars(length(min = 1))] String);

impl AttemptToken {
    /// Gives the token's schema its least length, 1, which a schema of the token as it is read takes from `String` without, since it is read through `try_from`.
    fn not_empty(schema: &mut Schema) {
        schema.insert("minLength".to_owned(), 1.into());
    }

    /// Returns the token as what runs the attempt shows it.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl TryFrom<String> for AttemptToken {
    type Error = Refusal;

    /// Reads the token, and refuses the empty text, which calls the program as nobody.
    fn try_from(text: String) -> Result<Self, Refusal> {
        if text.is_empty() {
            return Err(Refusal::new(
                Code::BadRef,
                "An attempt token is never empty.",
            ));
        }
        Ok(Self(text))
    }
}

impl Debug for AttemptToken {
    /// Writes that it is an attempt token, and never the token.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("AttemptToken(…)")
    }
}

/// What a call answers that hands nothing back: that it was taken. It never holds `retire`, which tells a runner (of a pool) the opposite.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("not" = { "required": ["retire"] }))]
pub struct Acknowledged {
    /// Never there: an answer that holds it is another answer, whatever its value.
    #[serde(default, skip_serializing, deserialize_with = "never")]
    #[schemars(skip)]
    retire: (),
}

/// Refuses `retire`, whatever its value: it is asked only where the field is there.
fn never<'de, D: Deserializer<'de>>(_: D) -> Result<(), D::Error> {
    Err(serde::de::Error::custom(
        "an answer that says `retire` is no answer that the call was taken",
    ))
}

/// What a call answers a runner (of a pool) that is not its pool's active one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NotActive {
    /// Always true: the runner (of a pool) is to retire.
    #[serde(deserialize_with = "only_true")]
    #[schemars(extend("const" = true))]
    retire: bool,
}

impl Default for NotActive {
    /// Returns the one answer: to retire.
    fn default() -> Self {
        Self { retire: true }
    }
}

/// Reads `retire`, which is true alone.
fn only_true<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    if bool::deserialize(deserializer)? {
        Ok(true)
    } else {
        Err(serde::de::Error::custom("`retire` is true alone"))
    }
}

/// The samples' runner (of a pool), with the release and the build that it runs.
fn caller() -> (RunnerId, RunnerVersion, RunnerBuild) {
    (
        RunnerId::named("runner-7f9c"),
        RunnerVersion::named("1.2.3"),
        RunnerBuild::named("1a2b3c4"),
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

impl Sample for RegisterCall {
    fn samples() -> Vec<Self> {
        let (runner, version, build) = caller();
        vec![Self {
            runner,
            version,
            build,
        }]
    }
}

impl Sample for ClaimCall {
    /// Returns a call that lists one attempt, and one that could not read all that its pool holds.
    fn samples() -> Vec<Self> {
        let of = |attempts| {
            let (runner, version, build) = caller();
            Self {
                runner,
                version,
                build,
                attempts,
                wait_s: Seconds::new(NonZeroU32::new(30).unwrap_or(NonZeroU32::MIN)),
            }
        };
        vec![of(Some(vec![first()])), of(None)]
    }
}

impl Sample for ReturnCall {
    /// Returns a return of the same attempt for each way in which one is lost that a runner (of a pool) says, the one that never started with why.
    fn samples() -> Vec<Self> {
        let AttemptRef {
            card,
            turn,
            attempt,
        } = first();
        [
            (ReturnedLoss::NeverStarted, Some(WhyNeverStarted::TooLate)),
            (ReturnedLoss::Crashed, None),
            (ReturnedLoss::Preempted, None),
            (ReturnedLoss::Unreachable, None),
        ]
        .into_iter()
        .map(|(how, why)| {
            let (runner, version, build) = caller();
            Self {
                runner,
                version,
                build,
                card,
                turn,
                attempt,
                how,
                why: why.map(Open::Known),
            }
        })
        .collect()
    }
}

impl Sample for RetireCall {
    fn samples() -> Vec<Self> {
        let (runner, version, build) = caller();
        vec![Self {
            runner,
            version,
            build,
        }]
    }
}

impl Sample for Acknowledged {
    fn samples() -> Vec<Self> {
        vec![Self::default()]
    }
}

impl Sample for ReturnAnswer {
    /// Returns the answer that the return was taken, and the one to a runner (of a pool) that is not its pool's active one.
    fn samples() -> Vec<Self> {
        vec![
            Self::Acknowledged(Acknowledged::default()),
            Self::NotActive(NotActive::default()),
        ]
    }
}

impl Sample for ClaimAnswer {
    /// Returns an answer that hands each work order of the samples, of which the first alone is there as its engine signed it too, and alone says when it was handed out, stops card 2's first attempt and finds card 3's lapsed; an answer that hands nothing; and the answer to a runner (of a pool) that is not its pool's active one.
    fn samples() -> Vec<Self> {
        let claimed = once(Some(Time::sample())).chain(repeat(None));
        let claims = WorkOrder::samples()
            .into_iter()
            .zip(claimed)
            .zip([true, false])
            .filter_map(|((order, claimed), signed)| {
                let written = serde_json::to_value(&order).ok()?;
                Some(HandedClaim {
                    card: order.card,
                    turn: order.turn,
                    attempt: order.attempt,
                    attempt_token: AttemptToken("an-attempt-token".to_owned()),
                    signed_order: signed.then(|| SignedOrder {
                        text: written.to_string(),
                        key: "k".repeat(43),
                        signature: "s".repeat(85) + "A",
                    }),
                    work_order: HandedOrder(written.as_object()?.clone()),
                    claimed,
                })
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
            Self::NotActive(NotActive::default()),
        ]
    }
}
