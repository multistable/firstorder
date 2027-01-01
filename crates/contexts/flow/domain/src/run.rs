// SPDX-License-Identifier: Apache-2.0
//! A card's run: what the program keeps of the card's progress, folded from the card's log, so that folding it again, in its order, gives the run again.

use std::collections::BTreeMap;

use wire::Open;
use wire::board::{ActorId, CardMoved, LinkId, Seq, TagId, Why};
use wire::flow::{Occasion, SessionNumber, UsdMicros};
use wire::landing::PullState;
use wire::log::Entry;

use crate::news::{News, Wake, news};
use crate::said::{Said, declines};
use crate::session::{Session, opened, read};
use crate::turn::{Ended, Moved, Turn, TurnEvent};

/// What the program keeps of one card's progress, folded from the card's log: its sessions, its turn, how the one that acted last ended, what its turns have cost, its news that wakes, the state (of a pull) that its last pull line (of the log) of each link holds, the line (of the log) that put each of its tags in effect on it, whether it was handed on since its last turn ended, the card's reporter and its owner, and what its lines (of the log) still owe.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    /// The card's sessions, each by its number.
    pub sessions: BTreeMap<SessionNumber, Session>,
    /// The turn that runs, or how the last one ended.
    pub turn: Turn,
    /// How the card's turn that acted last ended: its last turn that was no answering turn, since an answering turn works on a question of the card's and not on the card. It stays while a later turn runs.
    pub acted_last: Option<Ended>,
    /// What the card's turns are known to have cost: the sum of the spends of the ends that settled them.
    pub spent: UsdMicros,
    /// The card's lines (of the log) of news that wake, in the order of the log.
    pub wakes: Vec<Wake>,
    /// The platform's moves that the card's lines (of the log) still call for, one of a decision's lines and one of a pull's, until the card next moves, closes or opens again.
    pub follows: Follows,
    /// The state (of a pull) that the card's last pull line (of the log) of each link holds, by the link that ties the pull to the card, until the link is removed.
    pub pulls: BTreeMap<LinkId, PullState>,
    /// The line (of the log) that put each tag on the card in effect, by the tag, until the tag is removed: the first that did, where others put it there again while it stood.
    pub tagged: BTreeMap<TagId, Seq>,
    /// The turn that a line (of the log) owes the card with no news: the telling of a decline, a reopen's, or the build of a consult that went unanswered, until a turn begins for it.
    pub owed: Option<Owed>,
    /// Whether the card was handed on since its last turn ended.
    pub handed_on: bool,
    /// The card's reporter, as the line (of the log) that created the card names them.
    pub reporter: Option<ActorId>,
    /// The card's owner, as the line (of the log) that created the card names them, else its reporter, until a `card.owner_set` names another.
    pub owner: Option<ActorId>,
}

/// The platform's move that a line (of the log) calls for, by its code, which follows that line, as the run's definition on the flow's page says. Where it goes, and whether it stands, the board's offer says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    /// `accepted`, after `card.accepted`.
    Accepted,
    /// `declined`, after `card.declined`.
    Declined,
    /// `duplicate`, after a link of the kind `duplicate`.
    Duplicate,
    /// `pull_opened`, after `pull.opened`.
    PullOpened,
    /// `last_merged`, after a `pull.merged` that leaves no pull of the card open.
    LastMerged,
}

impl Follow {
    /// Returns whether a pull's line calls for the move, its opening or its last merge; else a decision's line does, a yes, a no or a duplicate link.
    #[must_use]
    pub const fn of_a_pull(self) -> bool {
        match self {
            Self::Accepted | Self::Declined | Self::Duplicate => false,
            Self::PullOpened | Self::LastMerged => true,
        }
    }

    /// Returns the platform's code for the move.
    #[must_use]
    pub const fn why(self) -> Why {
        match self {
            Self::Accepted => Why::Accepted,
            Self::Declined => Why::Declined,
            Self::Duplicate => Why::Duplicate,
            Self::PullOpened => Why::PullOpened,
            Self::LastMerged => Why::LastMerged,
        }
    }
}

/// The platform's moves that a card's lines (of the log) still call for: one of a decision's lines and one of a pull's, so that a line takes the place of a move owed by a line of its own kind alone, and a move owed by the other kind stays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Follows {
    /// The move that the card's last yes, no or duplicate link calls for. Once every link of the kind `duplicate` is removed it may stay `Duplicate`, which is harmless: the board offers that move only while such a link stands on the card, and a link stands again only by a line (of the log) that calls for the move anew.
    decided: Option<Follow>,
    /// The move that the card's last opened pull or last merge calls for.
    pulled: Option<Follow>,
}

impl Follows {
    /// Returns these, with `follow` in the place of the move owed by a line of its own kind, and the move owed by the other kind kept.
    #[must_use]
    pub const fn called(self, follow: Follow) -> Self {
        if follow.of_a_pull() {
            Self {
                pulled: Some(follow),
                ..self
            }
        } else {
            Self {
                decided: Some(follow),
                ..self
            }
        }
    }

    /// Returns the move owed by a decision's lines, if one is.
    #[must_use]
    pub const fn decided(self) -> Option<Follow> {
        self.decided
    }

    /// Returns the move owed by a pull's lines, if one is.
    #[must_use]
    pub const fn pulled(self) -> Option<Follow> {
        self.pulled
    }
}

/// A turn owed to a card with no news, as the run's definition on the flow's page says: by a line (of the log) that says a no, by the card's opening again, or by a consult that went unanswered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owed {
    /// A no, by `card.declined` or by a move that declines: the card owes its reporter the telling of the decline.
    Declined,
    /// `card.reopened`: the card owes a turn for its reopen.
    Reopened,
    /// `consult.unanswered`: the card owes a build, which goes on without the answer that the last one asked for.
    Unanswered,
}

impl Owed {
    /// Returns the occasion of the turn that pays it.
    #[must_use]
    pub const fn occasion(self) -> Occasion {
        match self {
            Self::Declined => Occasion::Declined,
            Self::Reopened => Occasion::Reopened,
            Self::Unanswered => Occasion::Unanswered,
        }
    }
}

/// Folds `entry` into `run`, the run that the card's log made before it.
#[must_use]
pub fn fold(run: Run, entry: &Entry) -> Run {
    let mut wakes = run.wakes;
    match news(entry) {
        Some(News::Wakes) => wakes.push(Wake {
            seq: entry.seq,
            at: entry.at,
        }),
        Some(News::Rides) | None => {}
    }
    let run = Run { wakes, ..run };
    match Said::of(&entry.event) {
        Said::Turn(event) => turned(run, event, entry),
        Said::Accepted => Run {
            follows: run.follows.called(Follow::Accepted),
            ..run
        },
        Said::Declined => Run {
            follows: run.follows.called(Follow::Declined),
            owed: after_a_no(&run),
            ..run
        },
        Said::Duplicate => Run {
            follows: run.follows.called(Follow::Duplicate),
            ..run
        },
        Said::Created { reporter, owner } => Run {
            reporter: Some(*reporter),
            owner: Some(*owner),
            ..run
        },
        Said::Owned(owner) => Run {
            owner: Some(*owner),
            ..run
        },
        Said::Moved(moved) => after_a_move(run, moved, &entry.actor),
        Said::Closed => Run {
            follows: Follows::default(),
            ..run
        },
        Said::Reopened => Run {
            follows: Follows::default(),
            owed: Some(Owed::Reopened),
            ..run
        },
        Said::Unanswered => Run {
            owed: Some(Owed::Unanswered),
            ..run
        },
        Said::HandedOn => Run {
            handed_on: true,
            ..run
        },
        Said::PullOpened(link) => found(run, link, &PullState::Open),
        Said::PullMerged(link, commit) => found(
            run,
            link,
            &PullState::Merged {
                commit: commit.clone(),
            },
        ),
        Said::PullClosed(link) => found(run, link, &PullState::Closed),
        Said::Unlinked(link) => {
            let mut pulls = run.pulls;
            pulls.remove(link);
            Run { pulls, ..run }
        }
        Said::Tagged(tag) => tagged(run, tag, Some(entry.seq)),
        Said::Untagged(tag) => tagged(run, tag, None),
        Said::Taken | Said::HandedBack | Said::Asked(_) | Said::Consulted | Said::Nothing => run,
    }
}

/// Folds a pull line (of the log) that found the pull that `link` ties to the card in `state` into `run`: the state kept as the link's last, and the move that the line calls for, `pull_opened` after an opening, and `last_merged` after a merge that leaves no pull of the card open.
fn found(run: Run, link: &LinkId, state: &PullState) -> Run {
    let mut pulls = run.pulls;
    pulls.insert(*link, state.clone());
    let open = pulls.values().any(|state| *state == PullState::Open);
    let follow = match state {
        PullState::Open => Some(Follow::PullOpened),
        PullState::Merged { commit: _ } if !open => Some(Follow::LastMerged),
        PullState::Merged { commit: _ } | PullState::Closed => None,
    };
    Run {
        follows: follow.map_or(run.follows, |follow| run.follows.called(follow)),
        pulls,
        ..run
    }
}

/// Folds into `run` that the line (of the log) `seq` put `tag` on the card, which changes nothing where the tag stands on it already, or, where there is none, that the card carries `tag` no more.
fn tagged(run: Run, tag: &TagId, seq: Option<Seq>) -> Run {
    let mut tagged = run.tagged;
    match seq {
        Some(seq) => {
            tagged.entry(tag.clone()).or_insert(seq);
        }
        None => {
            tagged.remove(tag);
        }
    }
    Run { tagged, ..run }
}

/// Folds `moved`, a move of the card by `actor`, into `run`: nothing before it is left to follow, and a move that says a no owes what a no does.
fn after_a_move(run: Run, moved: &CardMoved, actor: &ActorId) -> Run {
    let owed = if declines(moved, actor, run.reporter.as_ref(), run.owner.as_ref()) {
        after_a_no(&run)
    } else {
        run.owed
    };
    Run {
        follows: Follows::default(),
        owed,
        ..run
    }
}

/// Returns what a card owes after a no: the telling of the decline, where a turn has acted on the card; else what it owed before, since a no that no turn acted on owes no telling, then or later.
fn after_a_no(run: &Run) -> Option<Owed> {
    if run.sessions.is_empty() {
        run.owed
    } else {
        Some(Owed::Declined)
    }
}

/// Returns how `turn` ended, where it ended and was no answering turn: the card's turn that acted last.
fn acted_last(turn: &Turn) -> Option<Ended> {
    match turn {
        Turn::Settled(ended) => ended
            .as_ref()
            .filter(|ended| !ended.answers_a_consult())
            .cloned(),
        Turn::Running(_) => None,
    }
}

/// Folds a turn's `event`, of the line (of the log) `entry`, into `run`.
fn turned(run: Run, event: TurnEvent<'_>, entry: &Entry) -> Run {
    let seq = entry.seq;
    let (turn, moved) = run.turn.after(event, entry.at);
    match moved {
        Moved::Began(started) => Run {
            sessions: opened(run.sessions, started, seq),
            turn,
            owed: run
                .owed
                .filter(|owed| started.occasion != Open::Known(owed.occasion())),
            ..run
        },
        Moved::Settled {
            session,
            read_through,
            spend,
        } => Run {
            sessions: read(run.sessions, session, read_through),
            acted_last: acted_last(&turn).or(run.acted_last),
            turn,
            spent: run.spent.saturating_add(spend),
            handed_on: false,
            ..run
        },
        Moved::Within => Run { turn, ..run },
    }
}
