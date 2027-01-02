// SPDX-License-Identifier: Apache-2.0
//! News: the lines (of the log) about a card that a person wrote, by their own hand or by their laptop's session, as the card's sessions hear them. Each wakes a session or rides to its next turn, and news that wakes gathers before it begins a turn.

use wire::board::{Seq, Via};
use wire::log::{Entry, Event};
use wire::{Open, Time};

/// How many seconds news gathers after its last line (of the log) that wakes.
pub const GATHERS_FOR_SECONDS: u32 = 10;

/// How many seconds, at the most, news gathers after its first line (of the log) that wakes.
pub const GATHERS_AT_MOST_SECONDS: u32 = 30;

/// What a line (of the log) of news does to the session that hears it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// It wakes the session: a turn begins for it once the news has gathered.
    Wakes,
    /// It rides to the session's next turn, and begins none.
    Rides,
}

/// A line (of the log) of news that wakes, as a run keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wake {
    /// Its `seq`.
    pub seq: Seq,
    /// When it was written.
    pub at: Time,
}

/// Returns what `entry` is as news, or none where it is no news: no person wrote it, by their own hand or by their laptop's session, or its kind tells a session nothing.
#[must_use]
pub fn news(entry: &Entry) -> Option<News> {
    if !by_a_person(&entry.via) {
        return None;
    }
    match &entry.event {
        Event::CommentAdded(_)
        | Event::AskAnswered(_)
        | Event::CardHandedBack(_)
        | Event::CardMoved(_) => Some(News::Wakes),
        Event::CardEdited(edited) => match edited.body {
            Some(_) => Some(News::Wakes),
            None => Some(News::Rides),
        },
        Event::CardAssigned(_)
        | Event::CardTaken(_)
        | Event::TagAdded(_)
        | Event::TagRemoved(_) => Some(News::Rides),
        Event::CardCreated(_)
        | Event::CardAccepted(_)
        | Event::CardDeclined(_)
        | Event::CardClosed(_)
        | Event::CardReopened(_)
        | Event::CardSplit(_)
        | Event::CardOwnerSet(_)
        | Event::CommentEdited(_)
        | Event::CommentWithdrawn(_)
        | Event::NoteAdded(_)
        | Event::LinkAdded(_)
        | Event::LinkRemoved(_)
        | Event::FileAttached(_)
        | Event::AskPut(_)
        | Event::AskShown(_)
        | Event::AskWithdrawn(_)
        | Event::CheckSet(_)
        | Event::CheckWaived(_)
        | Event::ProofGiven(_)
        | Event::ConsultAsked(_)
        | Event::ConsultUnanswered(_)
        | Event::HandoverGiven(_)
        | Event::TurnStarted(_)
        | Event::AttemptLost(_)
        | Event::TurnStopping(_)
        | Event::TurnEnded(_)
        | Event::CardHandedOn(_)
        | Event::PullOpened(_)
        | Event::PullMerged(_)
        | Event::PullClosed(_)
        | Event::AttemptClaimed(_)
        | Event::AttemptStarted(_)
        | Event::EffectFailed(_)
        | Event::GrantGiven(_)
        | Event::GrantRevoked(_)
        | Event::OrgCreated(_)
        | Event::PolicyChanged(_)
        | Event::IdentityBound(_)
        | Event::IdentityUnbound(_)
        | Event::TokenEnded(_)
        | Event::InstallationBound(_)
        | Event::OrgPaused(_)
        | Event::OrgResumed(_) => None,
    }
}

/// Returns whether an act through `via` is a person's: through the page, the command line, Linear or Slack, a door that the program does not know, or a laptop, whose session acts for its person. A turn's, an extension's, an automation's and the program's own are not.
const fn by_a_person(via: &Open<Via>) -> bool {
    match via {
        Open::Known(Via::Page | Via::Cli | Via::Linear | Via::Slack | Via::Laptop)
        | Open::Unknown(_) => true,
        Open::Known(Via::Turn | Via::Extension | Via::Automation | Via::Engine) => false,
    }
}

/// Returns when the news of `wakes` past the line (of the log) `through` has gathered: `GATHERS_FOR_SECONDS` after its last line (of the log), and never past `GATHERS_AT_MOST_SECONDS` after its first. None where none of it is past `through`.
pub(crate) fn gathered(wakes: &[Wake], through: Seq) -> Option<Time> {
    let past = || {
        wakes
            .iter()
            .filter(|wake| wake.seq > through)
            .map(|wake| wake.at)
    };
    let first = past().min()?;
    let last = past().max()?;
    Some(
        last.plus_seconds(GATHERS_FOR_SECONDS)
            .min(first.plus_seconds(GATHERS_AT_MOST_SECONDS)),
    )
}
