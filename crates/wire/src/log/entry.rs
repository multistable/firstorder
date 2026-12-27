// SPDX-License-Identifier: Apache-2.0
//! An entry: one line of the log, as it leaves the program.
//!
//! Inside the program a stored payload is read into today's type of its kind where it is read. Outside, a kind's payload has one definition, which only grows, so a reader of an older shape still reads a newer entry. Which shape the store wrote, its `v`, stays inside: [`Event::KINDS`] gives it to the store, and no entry carries it, since an outside reader has nothing to branch on it for, and a change that cannot grow is a new kind.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{ActorId, CardId, PolicyNumber, Seq, Spot, Via};
use crate::log::Event;
use crate::sample::Sample;
use crate::{Open, Time};

/// One line of the log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(into = "Line", try_from = "Line")]
pub struct Entry {
    /// The line's number in the whole log, which orders every line.
    pub seq: Seq,
    /// The card that the line is about, and the card's revision after it. Absent from a line about the organisation.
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

/// An entry as it is written: its spot as two fields, present together or absent together.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("dependentRequired" = {"card": ["revision"], "revision": ["card"]}))]
struct Line {
    /// The line's number in the whole log, which orders every line.
    seq: Seq,
    /// The card that the line is about. Absent from a line about the organisation, and present where `revision` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    card: Option<CardId>,
    /// The card's revision after the line: how many lines the card has, this one the last, from 1. Absent from a line about the organisation, and present where `card` is.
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

impl Sample for Entry {
    /// Returns one line of each kind, each on a card, the first with no cause.
    fn samples() -> Vec<Self> {
        Event::samples()
            .into_iter()
            .zip(1_u64..)
            .filter_map(|(event, n)| {
                Some(Self {
                    seq: Seq::new(n)?,
                    spot: Some(Spot {
                        card: CardId::numbered(1),
                        revision: NonZeroU32::new(u32::try_from(n).ok()?)?,
                    }),
                    at: Time::sample(),
                    actor: ActorId::numbered(2),
                    via: Via::Laptop.into(),
                    event,
                    policy: PolicyNumber::new(NonZeroU32::MIN),
                    cause: Seq::new(n - 1),
                })
            })
            .collect()
    }
}
