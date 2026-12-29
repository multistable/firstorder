// SPDX-License-Identifier: Apache-2.0
//! The feed's lines: what a reader outside is answered of the log, one JSON object a line, each an item or the page's end.
//!
//! An item is an entry as this reader may see it. The entry's own shape requires a payload, and a reader is told of some lines without it, so an item is a shape of its own, whose whole form is written as the entry is.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::ser::Error as _;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::board::{ActorId, Addressee, CardId, PolicyNumber, Seq, Via};
use crate::log::{Entry, Event};
use crate::sample::Sample;
use crate::{Grows, Open, Refused, Time};

/// One line of a page of the feed, from a set that may grow, written as one field named for the case.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(transform = crate::open::open_keyed)]
pub enum FeedLine {
    /// A line of the log, as its reader may see it.
    Item(Box<FeedItem>),
    /// The page's last line, which says why it ended. An answer that breaks off before it is not whole.
    End(FeedEnd),
}

/// A line of the log, as its reader may see it: whole, as an entry is written; without its payload, where it holds private words that the reader may not see; or by its number, its card and its kind alone, where a newer program wrote it, of a kind, or a shape of its kind, that the program does not know.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FeedItem {
    /// The line's number in the whole log, which orders every line.
    seq: Seq,
    /// The card that the line is about. Absent from a line about the organisation.
    #[serde(skip_serializing_if = "Option::is_none")]
    card: Option<CardId>,
    /// The card's revision after the line. Absent from a line about the organisation, and from one of a kind, or a shape of its kind, that the program does not know.
    #[serde(skip_serializing_if = "Option::is_none")]
    revision: Option<NonZeroU32>,
    /// When the line was written, by the database's clock. Absent from a line of a kind, or a shape of its kind, that the program does not know.
    #[serde(skip_serializing_if = "Option::is_none")]
    at: Option<Time>,
    /// Who did what the line says. Absent from a line of a kind, or a shape of its kind, that the program does not know.
    #[serde(skip_serializing_if = "Option::is_none")]
    actor: Option<ActorId>,
    /// Through which door the act came. Absent from a line of a kind, or a shape of its kind, that the program does not know.
    #[serde(skip_serializing_if = "Option::is_none")]
    via: Option<Open<Via>>,
    /// What happened, as `events.json` lists the kinds, which may grow.
    kind: String,
    /// The kind's own fields, as the definition of `events.json` named for the kind says. Absent where the line holds private words that this reader may not see, or may hold some and the program cannot read its card, and from a line of a kind, or a shape of its kind, that the program does not know.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Map<String, Value>")]
    payload: Option<Payload>,
    /// Whom the private words that this reader may not see are for. Absent from every other line, and where the program cannot read the line's card.
    #[serde(skip_serializing_if = "Option::is_none")]
    to: Option<Open<Addressee>>,
    /// The number of the policy that judged the act. Absent from a line of a kind, or a shape of its kind, that the program does not know.
    #[serde(skip_serializing_if = "Option::is_none")]
    policy: Option<PolicyNumber>,
    /// The `seq` of the line that led to this one. Absent from a line that no other line led to, and from one of a kind, or a shape of its kind, that the program does not know.
    #[serde(skip_serializing_if = "Option::is_none")]
    cause: Option<Seq>,
}

impl FeedItem {
    /// Returns the line `entry` whole, written as the entry is.
    #[must_use]
    pub fn whole(entry: &Entry) -> Self {
        Self {
            payload: Some(Payload(entry.event.clone())),
            ..Self::withheld(entry, None)
        }
    }

    /// Returns the line `entry` without its payload, whose private words are for `to`, where that is known.
    #[must_use]
    pub fn withheld(entry: &Entry, to: Option<Open<Addressee>>) -> Self {
        Self {
            seq: entry.seq,
            card: entry.spot.map(|spot| spot.card),
            revision: entry.spot.map(|spot| spot.revision),
            at: Some(entry.at),
            actor: Some(entry.actor),
            via: Some(entry.via.clone()),
            kind: entry.event.kind().to_owned(),
            payload: None,
            to,
            policy: Some(entry.policy),
            cause: entry.cause,
        }
    }

    /// Returns the line `seq`, about `card` where it is about one, of the kind `kind`, which a newer program wrote: of a kind, or a shape of its kind, that the program does not know.
    #[must_use]
    pub const fn newer(seq: Seq, card: Option<CardId>, kind: String) -> Self {
        Self {
            seq,
            card,
            revision: None,
            at: None,
            actor: None,
            via: None,
            kind,
            payload: None,
            to: None,
            policy: None,
            cause: None,
        }
    }
}

/// An event's payload alone, written as the event writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Payload(Event);

impl Serialize for Payload {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let written = serde_json::to_value(&self.0).map_err(S::Error::custom)?;
        written.get("payload").serialize(serializer)
    }
}

/// The end of a page of the feed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FeedEnd {
    /// Why the page ended.
    pub why: Open<FeedWhy>,
    /// How far the log was read for this page, as a line's number, after which the next page is asked for: the last line read, whether it was shown or passed over; where no line was read, the `after` that the request named; and, of a page of one card that ended for `closed`, how far the whole log had come, where that is further. It says nothing of what the log holds. Absent where the request named no line and the log holds none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<Seq>,
}

/// Why a page of the feed ended, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum FeedWhy {
    /// The page holds as many items as a page may, or as many lines were read for it as may be for one, and lines may stand past them.
    Limit,
    /// The log held no more for this reader when it was read. It says nothing of a card that is closed, nor of a board that is.
    Closed,
}

impl Grows for FeedWhy {}

/// What a request for the feed is answered: the lines of a page, each on a line of its own, or one refusal alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum FeedAnswer {
    /// One line of the page.
    Line(FeedLine),
    /// The refusal of the request, which answers no line.
    Refused(Refused),
}

impl Sample for FeedLine {
    /// Returns each sample entry whole; a comment without its words, for a known addressee and for none known; a line of a newer program's kind, which names no card; and the end of a page for each reason, with how far the log was read and without.
    fn samples() -> Vec<Self> {
        let entries = Entry::samples();
        let comment = entries
            .iter()
            .find(|entry| entry.event.kind() == "comment.added");
        let withheld: Vec<FeedItem> = comment
            .into_iter()
            .flat_map(|entry| {
                [Some(Addressee::Engineer.into()), None].map(|to| FeedItem::withheld(entry, to))
            })
            .collect();
        let newer = Seq::new(5).map(|seq| FeedItem::newer(seq, None, "card.painted".to_owned()));
        let mut lines: Vec<FeedItem> = entries.iter().map(FeedItem::whole).collect();
        lines.extend(withheld);
        lines.extend(newer);
        let ends = [(FeedWhy::Limit, Seq::new(5)), (FeedWhy::Closed, None)].map(|(why, after)| {
            Self::End(FeedEnd {
                why: Open::Known(why),
                after,
            })
        });
        lines
            .into_iter()
            .map(|item| Self::Item(Box::new(item)))
            .chain(ends)
            .collect()
    }
}
