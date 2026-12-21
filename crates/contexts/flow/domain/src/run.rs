// SPDX-License-Identifier: Apache-2.0
//! A card's run: what the program keeps of the card's progress, folded from the card's log, so that folding it again, in its order, gives the run again.

use std::collections::{BTreeMap, BTreeSet};

use wire::Open;
use wire::board::{ActorId, LinkId, Role, Seq, Why};
use wire::flow::{Occasion, SessionNumber, UsdMicros};
use wire::log::Entry;

use crate::news::{News, Wake, news};
use crate::said::{Said, declines};
use crate::session::{Session, opened, read};
use crate::turn::{Moved, Turn, TurnEvent};

/// What the program keeps of one card's progress, folded from the card's log: its sessions, its turn, what its turns have cost, its news that wakes, and what its lines (of the log) still owe.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    /// The card's sessions, each by its number.
    pub sessions: BTreeMap<SessionNumber, Session>,
    /// The turn that runs, or how the last one ended.
    pub turn: Turn,
    /// What the card's turns are known to have cost: the sum of the spends of the ends that settled them.
    pub spent: UsdMicros,
    /// The card's lines (of the log) of news that wake, in the order of the log.
    pub wakes: Vec<Wake>,
    /// The platform's moves that the card's lines (of the log) still call for, one for each holder of law 10, until the card next moves, closes or opens again.
    pub follows: Follows,
    /// The card's pulls that are open, each by the link that ties it to the card, as the pull lines (of the log) found them.
    pub open_pulls: BTreeSet<LinkId>,
    /// The turn that a line (of the log) owes the card with no news: the telling of a decline, or a reopen's, until a turn begins for it.
    pub owed: Option<Owed>,
    /// Whether the card was handed on since its last turn ended.
    pub handed_on: bool,
    /// The card's reporter, as the line (of the log) that created the card names them.
    pub reporter: Option<ActorId>,
}

/// The platform's move that a line (of the log) calls for, which follows that line, as the run's definition on the flow's page says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    /// `accepted`, into waiting to start, after `card.accepted`.
    Accepted,
    /// `declined`, into dropped, after `card.declined`.
    Declined,
    /// `duplicate`, into dropped, after a link of the kind `duplicate`, while such a link stands on the card.
    Duplicate,
    /// `pull_opened`, into working, after `pull.opened`, while a person holds the card and its work has not begun.
    PullOpened,
    /// `last_merged`, into done, after a `pull.merged` that leaves no pull of the card open, while a person holds the card and it is open.
    LastMerged,
}

impl Follow {
    /// Returns whether the move is one that a person's hold lets through, which stands only while a person holds the card; else it stands only while the program or no one holds it.
    #[must_use]
    pub const fn held(self) -> bool {
        match self {
            Self::Accepted | Self::Declined | Self::Duplicate => false,
            Self::PullOpened | Self::LastMerged => true,
        }
    }

    /// Returns the role that the move puts the card in.
    #[must_use]
    pub const fn to(self) -> Role {
        match self {
            Self::Accepted => Role::WaitingToStart,
            Self::Declined | Self::Duplicate => Role::Dropped,
            Self::PullOpened => Role::Working,
            Self::LastMerged => Role::Done,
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

/// The platform's moves that a card's lines (of the log) still call for: one for each of law 10's two holders, so that a line takes the place of a move owed under its own holder alone, and a move owed under the other stays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Follows {
    /// The move that the card's last yes, no or duplicate link calls for, which stands while the program or no one holds the card. Once every link of the kind `duplicate` is removed it may stay `Duplicate`, which is harmless: row 4 gives that move only while such a link stands on the card, and a link stands again only by a line (of the log) that calls for the move anew.
    unheld: Option<Follow>,
    /// The move that the card's last opened pull or last merge calls for, which stands while a person holds the card.
    held: Option<Follow>,
}

impl Follows {
    /// Returns these, with `follow` in the place of the move owed under its own holder, and the move owed under the other kept.
    #[must_use]
    pub const fn called(self, follow: Follow) -> Self {
        if follow.held() {
            Self {
                held: Some(follow),
                ..self
            }
        } else {
            Self {
                unheld: Some(follow),
                ..self
            }
        }
    }

    /// Returns the move owed while the program or no one holds the card, if one is.
    #[must_use]
    pub const fn unheld(self) -> Option<Follow> {
        self.unheld
    }

    /// Returns the move owed while a person holds the card, if one is.
    #[must_use]
    pub const fn held(self) -> Option<Follow> {
        self.held
    }
}

/// A turn owed to a card with no news, as the run's definition on the flow's page says: by a line (of the log) that says a no, or by the card's opening again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owed {
    /// A no, by `card.declined` or by a move that declines: the card owes its reporter the telling of the decline.
    Declined,
    /// `card.reopened`: the card owes a turn for its reopen.
    Reopened,
}

impl Owed {
    /// Returns the occasion of the turn that pays it.
    #[must_use]
    pub const fn occasion(self) -> Occasion {
        match self {
            Self::Declined => Occasion::Declined,
            Self::Reopened => Occasion::Reopened,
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
        Said::Turn(event) => turned(run, event, entry.seq),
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
        Said::Created(reporter) => Run {
            reporter: Some(*reporter),
            ..run
        },
        Said::Moved(moved) => Run {
            follows: Follows::default(),
            owed: if declines(moved, &entry.actor, run.reporter.as_ref()) {
                after_a_no(&run)
            } else {
                run.owed
            },
            ..run
        },
        Said::Closed => Run {
            follows: Follows::default(),
            ..run
        },
        Said::Reopened => Run {
            follows: Follows::default(),
            owed: Some(Owed::Reopened),
            ..run
        },
        Said::HandedOn => Run {
            handed_on: true,
            ..run
        },
        Said::PullOpened(link) => {
            let mut open_pulls = run.open_pulls;
            open_pulls.insert(*link);
            Run {
                follows: run.follows.called(Follow::PullOpened),
                open_pulls,
                ..run
            }
        }
        Said::PullMerged(link) => {
            let open_pulls = without(run.open_pulls, link);
            Run {
                follows: if open_pulls.is_empty() {
                    run.follows.called(Follow::LastMerged)
                } else {
                    run.follows
                },
                open_pulls,
                ..run
            }
        }
        Said::PullClosed(link) | Said::Unlinked(link) => Run {
            open_pulls: without(run.open_pulls, link),
            ..run
        },
        Said::Nothing => run,
    }
}

/// Returns `open_pulls` without the pull that `link` ties to the card.
fn without(mut open_pulls: BTreeSet<LinkId>, link: &LinkId) -> BTreeSet<LinkId> {
    open_pulls.remove(link);
    open_pulls
}

/// Returns what a card owes after a no: the telling of the decline, where a turn has acted on the card; else what it owed before, since a no that no turn acted on owes no telling, then or later.
fn after_a_no(run: &Run) -> Option<Owed> {
    if run.sessions.is_empty() {
        run.owed
    } else {
        Some(Owed::Declined)
    }
}

/// Folds a turn's `event`, the line (of the log) `seq`, into `run`.
fn turned(run: Run, event: TurnEvent<'_>, seq: Seq) -> Run {
    let (turn, moved) = run.turn.after(event);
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
            turn,
            spent: run.spent.saturating_add(spend),
            handed_on: false,
            ..run
        },
        Moved::Within => Run { turn, ..run },
    }
}
