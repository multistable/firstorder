// SPDX-License-Identifier: Apache-2.0
//! An entry: one line of the log, as it leaves the program.
//!
//! Inside the program a stored payload is read into today's type of its kind where it is read. Outside, a kind's payload has one definition, which only grows, so a reader of an older shape still reads a newer entry. Which shape the store wrote, its `v`, stays inside: [`Event::KINDS`] gives it to the store, and no entry carries it, since an outside reader has nothing to branch on it for, and a change that cannot grow is a new kind.

use std::num::{NonZeroU32, NonZeroU64};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Time;
use crate::board::{ActorId, CardId, Event};
use crate::sample::Sample;
use crate::{Grows, Open};

/// One line of the log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(into = "Line", try_from = "Line")]
pub struct Entry {
    /// The line's number in the whole log, which orders every line.
    pub seq: Seq,
    /// The card that the line is about, and the card's revision after it. Absent from a line about the install.
    pub spot: Option<Spot>,
    /// When the line was written, by the database's clock.
    pub at: Time,
    /// Who did what the line says.
    pub actor: ActorId,
    /// Through which door the act came.
    pub via: Open<Via>,
    /// What happened: the line's kind and its payload.
    #[serde(flatten)]
    pub event: Event,
    /// The number of the policy that judged the act.
    pub policy: PolicyNumber,
    /// The `seq` of the line that led to this one. Absent from a line that no other line led to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<Seq>,
}

/// A line's spot: the card that it is about, and the card's revision after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Spot {
    /// The card that the line is about.
    pub card: CardId,
    /// The card's revision after the line: how many lines the card has, this one the last, from 1.
    pub revision: NonZeroU32,
}

/// An entry as it is written: its spot as two fields, present together or absent together.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("dependentRequired" = {"card": ["revision"], "revision": ["card"]}))]
struct Line {
    /// The line's number in the whole log, which orders every line.
    seq: Seq,
    /// The card that the line is about. Absent from a line about the install, and present where `revision` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    card: Option<CardId>,
    /// The card's revision after the line: how many lines the card has, this one the last, from 1. Absent from a line about the install, and present where `card` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    revision: Option<NonZeroU32>,
    /// When the line was written, by the database's clock.
    at: Time,
    /// Who did what the line says.
    actor: ActorId,
    /// Through which door the act came.
    via: Open<Via>,
    /// What happened: the line's kind and its payload.
    #[serde(flatten)]
    event: Event,
    /// The number of the policy that judged the act.
    policy: PolicyNumber,
    /// The `seq` of the line that led to this one. Absent from a line that no other line led to.
    #[serde(skip_serializing_if = "Option::is_none")]
    cause: Option<Seq>,
}

impl From<Entry> for Line {
    fn from(entry: Entry) -> Self {
        Self {
            seq: entry.seq,
            card: entry.spot.map(|spot| spot.card),
            revision: entry.spot.map(|spot| spot.revision),
            at: entry.at,
            actor: entry.actor,
            via: entry.via,
            event: entry.event,
            policy: entry.policy,
            cause: entry.cause,
        }
    }
}

impl TryFrom<Line> for Entry {
    type Error = &'static str;

    /// Reads the spot from its two fields, and refuses a line that has one without the other.
    fn try_from(line: Line) -> Result<Self, &'static str> {
        let spot = match (line.card, line.revision) {
            (Some(card), Some(revision)) => Some(Spot { card, revision }),
            (None, None) => None,
            (Some(_), None) => {
                return Err("a line on a card says the card's revision after it");
            }
            (None, Some(_)) => return Err("a line that says a card's revision names the card"),
        };
        Ok(Self {
            seq: line.seq,
            spot,
            at: line.at,
            actor: line.actor,
            via: line.via,
            event: line.event,
            policy: line.policy,
            cause: line.cause,
        })
    }
}

/// The greatest whole number that every reader of JSON holds exactly, 2^53 − 1: a reader that keeps a number as a double, as JavaScript does, rounds one past it. Each whole number wider than 32 bits stops here, in its type and in its schema alike.
pub const GREATEST_EXACT: u64 = (1 << 53) - 1;

/// A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(try_from = "NonZeroU64")]
pub struct Seq(#[schemars(range(max = 9_007_199_254_740_991_u64))] NonZeroU64);

impl Seq {
    /// Returns the line's number `n`, which is none where `n` is 0 or past [`GREATEST_EXACT`].
    #[must_use]
    pub const fn new(n: u64) -> Option<Self> {
        if n > GREATEST_EXACT {
            return None;
        }
        match NonZeroU64::new(n) {
            Some(n) => Some(Self(n)),
            None => None,
        }
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> NonZeroU64 {
        self.0
    }
}

impl TryFrom<NonZeroU64> for Seq {
    type Error = String;

    /// Reads a line's number, which is at most [`GREATEST_EXACT`].
    fn try_from(n: NonZeroU64) -> Result<Self, String> {
        Self::new(n.get()).ok_or_else(|| {
            format!("{n} is no line's number: a line's number is at most {GREATEST_EXACT}.")
        })
    }
}

/// The number of a policy that the install took, from 1. A policy with a greater number was taken later.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct PolicyNumber(NonZeroU32);

impl PolicyNumber {
    /// Returns the policy numbered `n`.
    #[must_use]
    pub const fn new(n: NonZeroU32) -> Self {
        Self(n)
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> NonZeroU32 {
        self.0
    }
}

/// The door through which an act came, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Via {
    /// The web page.
    Page,
    /// A person's command line.
    Cli,
    /// An agent on a person's own machine.
    Laptop,
    /// An agent that the program started, in a pod of its own.
    Turn,
    /// The connector to Linear, for the person it heard.
    Linear,
    /// The connector to Slack, for the person it heard.
    Slack,
    /// An extension.
    Extension,
    /// The program itself, on its own account.
    Engine,
}

impl Grows for Via {}

impl Sample for Entry {
    /// Returns one line of each kind, each on a card, the first with no cause.
    fn samples() -> Vec<Self> {
        Event::samples()
            .into_iter()
            .zip(1_u64..)
            .filter_map(|(event, n)| {
                let seq = NonZeroU64::new(n)?;
                Some(Self {
                    seq: Seq(seq),
                    spot: Some(Spot {
                        card: CardId::numbered(1),
                        revision: NonZeroU32::new(u32::try_from(n).ok()?)?,
                    }),
                    at: Time::sample(),
                    actor: ActorId::numbered(2),
                    via: Via::Laptop.into(),
                    event,
                    policy: PolicyNumber(NonZeroU32::MIN),
                    cause: NonZeroU64::new(n - 1).map(Seq),
                })
            })
            .collect()
    }
}
