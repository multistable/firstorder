// SPDX-License-Identifier: Apache-2.0
//! A card's run: what the program keeps of the card's progress, folded from the card's log, so that folding it again, in its order, gives the run again.

use std::collections::BTreeMap;

use wire::access::Kind;
use wire::board::{ActorId, CardMoved, ConsultId, LinkId, Role, Seq, TagId, Why};
use wire::flow::{Occasion, SessionNumber, UsdMicros};
use wire::landing::PullState;
use wire::log::Entry;
use wire::{Open, Time};

use crate::news::{News, Wake, news};
use crate::said::{Said, closes, declines};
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
    /// The platform's moves that the card's lines (of the log) still call for, one of a decision's lines and one of a pull's, until the card next moves, closes or opens again; but a last merge's stays through a move on, from an open role into awaiting sign-off or landing.
    pub follows: Follows,
    /// The state (of a pull) that the card's last pull line (of the log) of each link holds, by the link that ties the pull to the card, until the link is removed.
    pub pulls: BTreeMap<LinkId, PullState>,
    /// The line (of the log) that put each tag on the card in effect, by the tag, until the tag is removed: the first that did, where others put it there again while it stood.
    pub tagged: BTreeMap<TagId, Seq>,
    /// The turn that a line (of the log) owes the card with no news: the telling of a decline, or a reopen's, until a turn begins for it.
    pub owed: Option<Owed>,
    /// The build that the card's last consult owes it, once that went unanswered or a hand-over answered it: until a build begins, for whatever occasion, or the card closes. It stands apart from `owed`, so that neither takes the other's place, whichever line (of the log) comes first.
    pub after_consult: Option<AfterConsult>,
    /// Whether the card was handed on since its last turn ended.
    pub handed_on: bool,
    /// The card's reporter, as the line (of the log) that created the card names them.
    pub reporter: Option<ActorId>,
    /// The card's owner, as the line (of the log) that created the card names them, else its reporter, until a `card.owner_set` names another.
    pub owner: Option<ActorId>,
}

impl Run {
    /// Returns when the turn asked that begins at `at` in `session` for `occasion`: when the turn did that it is begun again in the place of, where a stop ended that one before any pool claimed it; else `at`. A turn that the card owes anew is begun in the place of none, so this is asked before its start is folded, which pays what is owed.
    #[must_use]
    pub fn asked(&self, session: SessionNumber, occasion: &Open<Occasion>, at: Time) -> Time {
        let owed = [
            self.owed.map(Owed::occasion),
            self.after_consult.map(AfterConsult::occasion),
        ];
        if (owed.into_iter().flatten()).any(|owed| *occasion == Open::Known(owed)) {
            return at;
        }
        let last = match &self.turn {
            Turn::Settled(ended) => ended.as_ref(),
            Turn::Running(_) => None,
        };
        // An answering turn is the last and never the one that acted last, so a card may have one
        // of each to begin again.
        [last, self.acted_last.as_ref()]
            .into_iter()
            .flatten()
            .filter(|ended| ended.session == session && ended.occasion == *occasion)
            .find_map(|ended| ended.unclaimed_since)
            .unwrap_or(at)
    }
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

    /// Returns what of these is still owed once the card was moved on: `last_merged` alone, which the board holds back for as long as the card's sign-off is open.
    const fn once_moved_on(self) -> Self {
        let pulled = match self.pulled {
            Some(Follow::LastMerged) => self.pulled,
            Some(Follow::Accepted | Follow::Declined | Follow::Duplicate | Follow::PullOpened)
            | None => None,
        };
        Self {
            decided: None,
            pulled,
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

/// A turn owed to a card with no news, as the run's definition on the flow's page says: by a line (of the log) that says a no, or by the card's opening again. The later takes the other's place, since a decline is told of a closed card alone, and an opening again is worked on an open one. The build that a consult owes once it was settled is none of these: the run keeps it apart.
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

/// The build that a consult owes its card once it was settled, by how it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterConsult {
    /// The consult went unanswered: the build goes on without an answer.
    Unanswered,
    /// A hand-over answered this consult: the build goes on with the answer, once nothing holds it.
    Answered(ConsultId),
}

impl AfterConsult {
    /// Returns the occasion of the build that it owes.
    #[must_use]
    pub const fn occasion(self) -> Occasion {
        match self {
            Self::Unanswered => Occasion::Unanswered,
            Self::Answered(_) => Occasion::Answered,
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
            after_consult: None,
            ..run
        },
        Said::Reopened => Run {
            follows: Follows::default(),
            owed: Some(Owed::Reopened),
            ..run
        },
        Said::Unanswered => Run {
            after_consult: Some(AfterConsult::Unanswered),
            ..run
        },
        Said::Answered(given) => Run {
            after_consult: Some(AfterConsult::Answered(given.consult)),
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
        Said::Taken
        | Said::HandedBack
        | Said::Asked(_)
        | Said::AskSettled(_)
        | Said::Consulted
        | Said::Nothing => run,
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

/// Folds `moved`, a move of the card by `actor`, into `run`: nothing before it is left to follow, but a last merge where the card was moved on, from an open role into one that [`is_further_on`], a move that says a no owes what a no does, and one that closes the card owes the build of a consult no more. Who made the move is not asked. A move out of done or dropped leaves nothing, so that a card which somebody opens again is not closed at once.
fn after_a_move(run: Run, moved: &CardMoved, actor: &ActorId) -> Run {
    let owed = if declines(moved, actor, run.reporter.as_ref(), run.owner.as_ref()) {
        after_a_no(&run)
    } else {
        run.owed
    };
    let known = match &moved.from {
        Open::Known(_) => true,
        Open::Unknown(_) => false,
    };
    let follows = if known && !closes(&moved.from) && is_further_on(&moved.to) {
        run.follows.once_moved_on()
    } else {
        Follows::default()
    };
    Run {
        follows,
        owed,
        after_consult: run.after_consult.filter(|_| !closes(&moved.to)),
        ..run
    }
}

/// Returns whether a card that is moved into `role` waits for its end: in awaiting sign-off or landing. One that is moved into work, or put to a person, has more to be done, so that nothing ends it by itself but a later merge; and a role that the program does not know says nothing.
const fn is_further_on(role: &Open<Role>) -> bool {
    match role {
        Open::Known(Role::AwaitingSignoff | Role::Landing) => true,
        Open::Known(
            Role::Intake
            | Role::WaitingForYes
            | Role::WaitingToStart
            | Role::Working
            | Role::NeedsPerson
            | Role::Done
            | Role::Dropped,
        )
        | Open::Unknown(_) => false,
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

/// Folds a turn's `event`, of the line (of the log) `entry`, into `run`. The end of an answering turn leaves the turn that acted last as it was, and its session where it stood: what the card's log gained while no turn looked at the card is news to it still.
fn turned(run: Run, event: TurnEvent<'_>, entry: &Entry) -> Run {
    let (seq, at) = (entry.seq, entry.at);
    let asked = match event {
        TurnEvent::Started(started) => run.asked(started.session, &started.occasion, at),
        TurnEvent::Lost(_)
        | TurnEvent::Stopping(_)
        | TurnEvent::Ended(_)
        | TurnEvent::Claimed(_)
        | TurnEvent::Heard(_) => at,
    };
    let (turn, moved) = run.turn.after(event, seq, at, asked);
    match moved {
        Moved::Began(started) => Run {
            sessions: opened(run.sessions, started, seq),
            turn,
            owed: run
                .owed
                .filter(|owed| started.occasion != Open::Known(owed.occasion())),
            after_consult: run
                .after_consult
                .filter(|_| started.kind != Open::Known(Kind::Build)),
            ..run
        },
        Moved::Settled {
            session,
            read_through,
            spend,
        } => {
            let (sessions, acted_last) = match acted_last(&turn) {
                Some(ended) => (read(run.sessions, session, read_through), Some(ended)),
                None => (run.sessions, run.acted_last),
            };
            Run {
                sessions,
                acted_last,
                turn,
                spent: run.spent.saturating_add(spend),
                handed_on: false,
                ..run
            }
        }
        Moved::Within => Run { turn, ..run },
    }
}
