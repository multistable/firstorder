// SPDX-License-Identifier: Apache-2.0
//! The feed's lines: what a reader outside is answered of the log, one JSON object a line, each an item or the page's end; and a page of it as one object, which the command line answers.
//!
//! An item is an entry as this reader may see it. The entry's own shape requires a payload, and a reader is told of some lines without it, so an item is a shape of its own, whose whole form is written as the entry is.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::ser::Error as _;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::board::{ActorId, Addressee, CardId, NamedActor, PolicyNumber, Seq, Via};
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

/// A line of the log, as its reader may see it: whole, as an entry is written; without its payload, where it holds private words that the reader may not see; or by its number, its card and its kind alone, where it is a line that the program does not read, since it does not know it or its text is spoilt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FeedItem {
    /// The line's number in the whole log, which orders every line.
    seq: Seq,
    /// The card that the line is about. Absent from a line about the organisation.
    #[serde(skip_serializing_if = "Option::is_none")]
    card: Option<CardId>,
    /// The card's revision after the line. Absent from a line about the organisation, and from one that the program does not read, since it does not know it or its text is spoilt.
    #[serde(skip_serializing_if = "Option::is_none")]
    revision: Option<NonZeroU32>,
    /// When the line was written, by the database's clock. Absent from a line that the program does not read, since it does not know it or its text is spoilt.
    #[serde(skip_serializing_if = "Option::is_none")]
    at: Option<Time>,
    /// Who did what the line says. Absent from a line that the program does not read, since it does not know it or its text is spoilt.
    #[serde(skip_serializing_if = "Option::is_none")]
    actor: Option<ActorId>,
    /// Through which door the act came. Absent from a line that the program does not read, since it does not know it or its text is spoilt.
    #[serde(skip_serializing_if = "Option::is_none")]
    via: Option<Open<Via>>,
    /// What happened, as `events.json` lists the kinds, which may grow.
    kind: String,
    /// The kind's own fields, as the definition of `events.json` named for the kind says. Absent where the line holds private words that this reader may not see, or may hold some and the program cannot read its card, and from a line that the program does not read, since it does not know it or its text is spoilt.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Map<String, Value>")]
    payload: Option<Payload>,
    /// Whom the private words that this reader may not see are for. Absent from every other line, and where the program cannot read the line's card.
    #[serde(skip_serializing_if = "Option::is_none")]
    to: Option<Open<Addressee>>,
    /// The number of the policy that judged the act. Absent from a line that the program does not read, since it does not know it or its text is spoilt.
    #[serde(skip_serializing_if = "Option::is_none")]
    policy: Option<PolicyNumber>,
    /// The `seq` of the line that led to this one. Absent from a line that no other line led to, and from one that the program does not read, since it does not know it or its text is spoilt.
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

    /// Returns the line `seq`, about `card` where it is about one, of the kind `kind`, as a newer program's line is answered, and every other that the program does not read.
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

    /// Returns who did what the line says; none where the program does not read the line.
    #[must_use]
    pub const fn actor(&self) -> Option<ActorId> {
        self.actor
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
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FeedEnd {
    /// Why the page ended.
    pub why: Open<FeedWhy>,
    /// How far the log was read for this page, as a line's number, after which the next page is asked for: the last line read, whether it was shown or passed over; where no line was read, the `after` that the request named; and, of a page of one card that ended for `closed`, how far the whole log had come, where that is further. It says nothing of what the log holds. Absent where the request named no line and the log holds none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<Seq>,
    /// Whoever did what an item of the page says and has a name, each once, in the order of their actors' ids. Absent where none of them has one, and from the answer of an earlier program, which did not say.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub people: Vec<NamedActor>,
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

// Its two parts are `FeedItem` and `FeedEnd`, which it is published with; a client that keeps what a newer server wrote puts there what it kept of each.
/// A page of the feed as one object, 100 items at the most: its items, and its end, which says why it ended and after which line the next page begins. How many lines the log holds is not said, since a feed has no total.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FeedPage<I = FeedItem, E = FeedEnd> {
    /// The page's items, in the log's order.
    pub items: Vec<I>,
    /// The page's end.
    pub end: E,
}

impl FeedPage {
    /// The most items that a page holds as one object, and how many it holds at the most where its caller names no number.
    pub const MOST: usize = 100;
}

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
    /// Returns each sample entry whole; a comment without its words, for a known addressee and for none known; a line of a newer program's kind, which names no card; and the end of a page for each reason, with how far the log was read and whom it names, and without.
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
        let named = entries.first().map(|entry| NamedActor {
            actor: entry.actor,
            name: "Grace".to_owned(),
        });
        let ends = [
            (FeedWhy::Limit, Seq::new(5), named),
            (FeedWhy::Closed, None, None),
        ]
        .map(|(why, after, named)| {
            Self::End(FeedEnd {
                why: Open::Known(why),
                after,
                people: named.into_iter().collect(),
            })
        });
        lines
            .into_iter()
            .map(|item| Self::Item(Box::new(item)))
            .chain(ends)
            .collect()
    }
}

impl Sample for FeedPage {
    /// Returns a page that ended for its limit, of each sample item, and one with no item, of a log that holds none, each with the sample end of its reason.
    fn samples() -> Vec<Self> {
        let (mut items, mut ends) = (Vec::new(), Vec::new());
        for line in FeedLine::samples() {
            match line {
                FeedLine::Item(item) => items.push(*item),
                FeedLine::End(end) => ends.push(end),
            }
        }
        let pages = [items, Vec::new()].into_iter().zip(ends);
        pages.map(|(items, end)| Self { items, end }).collect()
    }
}
