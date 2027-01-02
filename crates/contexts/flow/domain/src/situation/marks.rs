// SPDX-License-Identifier: Apache-2.0
//! A card's marks: where in its log each thing that a card waits since was last said, by the number and the time of its line. A run keeps what those lines come to, and not which they were, since no step needs it.

use std::collections::BTreeMap;

use wire::Time;
use wire::board::{ActorId, AskId, CardMoved, Grounds, Seq, TagId};
use wire::flow::Since;
use wire::log::Entry;

use crate::run::{Run, fold};
use crate::said::{Said, closes, declines, holding};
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
    /// The platform moved it, by the step of the program's that it owed.
    PlatformMoved,
    /// A person took it.
    Taken,
    /// It was handed back to the program.
    HandedBack,
    /// This tag was put on it in effect, where it did not stand so.
    Tagged(TagId),
    /// This tag, which stood on it in effect, was taken off it.
    Untagged(TagId),
    /// This ask was put on it.
    Asked(AskId),
    /// This ask of its was answered or withdrawn, or the comment that it holds was passed on, for the first time.
    AskSettled(AskId),
    /// A build of its asked an investigation a question.
    Consulted,
    /// A consult on it went unanswered.
    Unanswered,
    /// A hand-over answered a consult on it.
    Answered,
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
    /// It was opened again, by `card.reopened` or by a move out of a role that closes a card.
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
    /// The ask by which the answer of the card's last hand-over was held, be it settled since or not. None where that answer was never held.
    answer_held_by: Option<AskId>,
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

    /// Returns the line (of the log) since which a build may go on with the answer of the card's last hand-over: the one that settled the ask that held it, or that hand-over, where the answer was never held or is held still.
    pub(crate) fn answered(&self) -> Mark {
        self.answer_held_by
            .and_then(|ask| self.last(&Marked::AskSettled(ask)))
            .unwrap_or_else(|| self.since(&[Marked::Answered]))
    }

    /// Marks `entry`, a line (of the log) after which the run stood as `before`.
    fn mark(&mut self, before: &Run, entry: &Entry) {
        let mark = Mark {
            seq: entry.seq,
            at: entry.at,
        };
        let (what, too) = match Said::of(&entry.event) {
            Said::Turn(event) => (turned(event), None),
            Said::Accepted => (Some(Marked::Decided), Some(Marked::Accepted)),
            Said::Duplicate => (Some(Marked::Decided), None),
            Said::Declined => (Some(Marked::Decided), Some(Marked::Declined)),
            Said::Moved(moved) => (Some(Marked::Moved), moved_too(moved, before, &entry.actor)),
            Said::Taken => (Some(Marked::Taken), None),
            Said::HandedBack => (Some(Marked::HandedBack), None),
            // The card stands so since the first of them.
            Said::Tagged(tag) if before.tagged.contains_key(tag) => (None, None),
            Said::Tagged(tag) => (Some(Marked::Tagged(tag.clone())), None),
            // One that stood plain on the card said nothing of it, and nor does its taking off.
            Said::Untagged(tag) if !before.tagged.contains_key(tag) => (None, None),
            Said::Untagged(tag) => (Some(Marked::Untagged(tag.clone())), None),
            Said::Asked(ask) => (Some(Marked::Asked(*ask)), None),
            // A comment may be passed on again: the first pass settled its ask.
            Said::AskSettled(ask) if self.last(&Marked::AskSettled(ask)).is_some() => (None, None),
            Said::AskSettled(ask) => (Some(Marked::AskSettled(ask)), None),
            Said::Consulted => (Some(Marked::Consulted), None),
            Said::Unanswered => (Some(Marked::Unanswered), None),
            Said::Answered(given) => {
                // The ask of a comment that is held is put before its hand-over's line, in one
                // unit with it.
                let ask = holding(given.comment);
                let put = self.last(&Marked::Asked(ask));
                self.answer_held_by = put.map(|_| ask);
                (Some(Marked::Answered), None)
            }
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

/// Returns what `moved`, a move by `actor` of the card whose run stood as `before`, says of the card besides that it moved, where it says more: that the platform made it, that it opened the card again, or that it said a no. One move says two of them: the platform's of a closed card whose merged pull was reverted opens the card again too, and is kept as the platform's alone, which counts for every state from a person's hold on; no program makes that move yet. No other does, since the platform's says no no, and a card is declined short of the gate, where none is closed.
fn moved_too(moved: &CardMoved, before: &Run, actor: &ActorId) -> Option<Marked> {
    let (reporter, owner) = (before.reporter.as_ref(), before.owner.as_ref());
    match &moved.grounds {
        Grounds::Platform(_) => Some(Marked::PlatformMoved),
        Grounds::Own | Grounds::Cited(_) => {
            if closes(&moved.from) && !closes(&moved.to) {
                Some(Marked::Reopened)
            } else {
                declines(moved, actor, reporter, owner).then_some(Marked::Declined)
            }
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
            answer_held_by: None,
        };
        let run = lines.iter().fold(Run::default(), |run, entry| {
            marks.mark(&run, entry);
            fold(run, entry)
        });
        Some(Self { run, marks })
    }
}
