// SPDX-License-Identifier: Apache-2.0
//! A card's marks: where in its log each thing that a card waits since was last said, by the number and the time of its line. A run keeps what those lines come to, and not which they were, since no step needs it.

use std::collections::BTreeMap;

use wire::Time;
use wire::board::{AskId, Seq, TagId};
use wire::flow::Since;
use wire::log::Entry;

use crate::run::{Run, fold};
use crate::said::{Said, declines};
use crate::turn::TurnEvent;

/// A line (of the log), by its number and its time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Mark {
    /// Its `seq`.
    pub(crate) seq: Seq,
    /// When it was written.
    pub(crate) at: Time,
}

impl From<Mark> for Since {
    fn from(mark: Mark) -> Self {
        Self {
            at: mark.at,
            line: Some(mark.seq),
        }
    }
}

/// What a line (of the log) says of a card that the card may wait since.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Marked {
    /// It moved.
    Moved,
    /// A person took it.
    Taken,
    /// It was handed back to the program.
    HandedBack,
    /// This tag was put on it in effect, where it did not stand so.
    Tagged(TagId),
    /// This tag was taken off it.
    Untagged(TagId),
    /// This ask was put on it.
    Asked(AskId),
    /// A build of its asked an investigation a question.
    Consulted,
    /// A consult on it went unanswered.
    Unanswered,
    /// A yes, a no or a duplicate link, which the platform's move follows.
    Decided,
    /// A yes, by `card.accepted`.
    Accepted,
    /// A no, by `card.declined` or by a move that declines.
    Declined,
    /// A pull of its opened, or merged.
    Pulled,
    /// It closed.
    Closed,
    /// It was opened again.
    Reopened,
    /// The program handed it on.
    HandedOn,
    /// A turn began.
    TurnStarted,
    /// A pool claimed an attempt.
    AttemptClaimed,
    /// An attempt was lost.
    AttemptLost,
    /// A turn was asked to stop.
    TurnStopping,
    /// A turn ended.
    TurnEnded,
}

/// A card's marks: its first line (of the log), and the last that says each thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Marks {
    /// The card's first line (of the log), which created it.
    first: Mark,
    /// The last line (of the log) that says each thing, where one does.
    last: BTreeMap<Marked, Mark>,
}

impl Marks {
    /// Returns the last line (of the log) that says `what` of the card, or none where none does.
    pub(crate) fn last(&self, what: &Marked) -> Option<Mark> {
        self.last.get(what).copied()
    }

    /// Returns the last line (of the log) that says one of `what`, else the card's first: a card may have come as it is from its creation on, as one that its creator took, and one that grew out of a split.
    pub(crate) fn since(&self, what: &[Marked]) -> Mark {
        what.iter()
            .filter_map(|what| self.last(what))
            .max()
            .unwrap_or(self.first)
    }

    /// Marks `entry`, a line (of the log) after which the run stood as `before`.
    fn mark(&mut self, before: &Run, entry: &Entry) {
        let mark = Mark {
            seq: entry.seq,
            at: entry.at,
        };
        let declined = |declines: bool| declines.then_some(Marked::Declined);
        let (what, too) = match Said::of(&entry.event) {
            Said::Turn(event) => (turned(event), None),
            Said::Accepted => (Some(Marked::Decided), Some(Marked::Accepted)),
            Said::Duplicate => (Some(Marked::Decided), None),
            Said::Declined => (Some(Marked::Decided), declined(true)),
            Said::Moved(moved) => (
                Some(Marked::Moved),
                declined(declines(
                    moved,
                    &entry.actor,
                    before.reporter.as_ref(),
                    before.owner.as_ref(),
                )),
            ),
            Said::Taken => (Some(Marked::Taken), None),
            Said::HandedBack => (Some(Marked::HandedBack), None),
            // The card stands so since the first of them.
            Said::Tagged(tag) if before.tagged.contains_key(tag) => (None, None),
            Said::Tagged(tag) => (Some(Marked::Tagged(tag.clone())), None),
            Said::Untagged(tag) => (Some(Marked::Untagged(tag.clone())), None),
            Said::Asked(ask) => (Some(Marked::Asked(*ask)), None),
            Said::Consulted => (Some(Marked::Consulted), None),
            Said::Unanswered => (Some(Marked::Unanswered), None),
            Said::Closed => (Some(Marked::Closed), None),
            Said::Reopened => (Some(Marked::Reopened), None),
            Said::HandedOn => (Some(Marked::HandedOn), None),
            Said::PullOpened(_) | Said::PullMerged(_, _) => (Some(Marked::Pulled), None),
            Said::Created {
                reporter: _,
                owner: _,
            }
            | Said::Owned(_)
            | Said::PullClosed(_)
            | Said::Unlinked(_)
            | Said::Nothing => (None, None),
        };
        for what in [what, too].into_iter().flatten() {
            self.last.insert(what, mark);
        }
    }
}

/// Returns what a turn's `event` says that a card may wait since. That an attempt was heard to run is no such thing: what was heard of it is what the store keeps.
const fn turned(event: TurnEvent<'_>) -> Option<Marked> {
    match event {
        TurnEvent::Started(_) => Some(Marked::TurnStarted),
        TurnEvent::Claimed(_) => Some(Marked::AttemptClaimed),
        TurnEvent::Lost(_) => Some(Marked::AttemptLost),
        TurnEvent::Stopping(_) => Some(Marked::TurnStopping),
        TurnEvent::Ended(_) => Some(Marked::TurnEnded),
        TurnEvent::Heard(_) => None,
    }
}

/// What a card's log says of it: the run that its lines fold into, which is all that a step reads, and beside it the card's marks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Logged {
    /// The run.
    pub run: Run,
    /// The marks.
    pub(crate) marks: Marks,
}

impl Logged {
    /// Returns what `lines`, every line (of the log) about one card in their order, say of it: its run, as [`fold`] folds them, and its marks. None where there is none.
    #[must_use]
    pub fn of(lines: &[Entry]) -> Option<Self> {
        let first = lines.first()?;
        let mut marks = Marks {
            first: Mark {
                seq: first.seq,
                at: first.at,
            },
            last: BTreeMap::new(),
        };
        let run = lines.iter().fold(Run::default(), |run, entry| {
            marks.mark(&run, entry);
            fold(run, entry)
        });
        Some(Self { run, marks })
    }
}
