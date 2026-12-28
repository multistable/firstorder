// SPDX-License-Identifier: Apache-2.0
//! The body of a command's unit, with no key: it reads the time and the given facts, decides and appends, over a unit that its caller opened and locked; and what the platform found of a card's pulls, and the lines of its turn that flow gives, each of which it appends undecided.

mod turn;

use std::num::NonZeroU32;

use board_domain::{Card, Written, decide, decide_platform, evolve};
use board_ports::{Facts, Failure, Line, Store, Wanted};
use wire::access::Caller;
use wire::board::{ActorId, Command, LinkId, LinkKind, PlatformCommand, Seq};
use wire::flow::{PullClosed, PullMerged, PullOpened};
use wire::landing::PullState;
use wire::log::Entry;
use wire::log::Event;
use wire::policy::Board;
use wire::{Code, Refusal, Time};

use crate::judging::Judging;
use crate::named::{self, Makes};

pub use turn::TurnLine;

/// What a unit acts on a card.
#[derive(Clone, Copy, Debug)]
pub enum Act<'a> {
    /// A command that `caller` sent, to `card` as the caller's lock read it, or as the unit's last act on it left it, absent where the store holds no such card.
    Sent {
        /// The card, as the lock read it or the last act left it.
        card: Option<&'a Card>,
        /// The command.
        command: &'a Command,
        /// Who sent it.
        caller: &'a Caller,
    },
    /// One of the platform's own commands, to `card` as the caller's lock read it, or as the unit's last act on it left it, made by the platform's actor.
    Platform {
        /// The card, as the lock read it or the last act left it.
        card: &'a Card,
        /// The command.
        command: PlatformCommand,
        /// The platform's actor.
        actor: ActorId,
    },
    /// What the platform found of the card's pulls, to `card` as the caller's lock read it, or as the unit's last act on it left it, made by the platform's actor: for each link, the state (of a pull) that its pull is in, which its caller says that the card's log is owed. It is no command, and nothing decides it: each becomes the line of its state, `pull.opened`, `pull.merged` or `pull.closed`, in the order given, where the policy that judges it states the card's board, as [`act`] says.
    Found {
        /// The card, as the lock read it or the last act left it.
        card: &'a Card,
        /// Each link, with the state of its pull.
        found: &'a [(LinkId, PullState)],
        /// The platform's actor.
        actor: ActorId,
    },
    /// The lines of the card's turn that flow gives, to `card` as the caller's lock read it, or as the unit's last act on it left it, made by the platform's actor. They are no command, and nothing decides them: each is written as given, in the order given, where the policy that judges them states the card's board, as [`act`] says.
    Turn {
        /// The card, as the lock read it or the last act left it.
        card: &'a Card,
        /// The lines, in the order that they are written in.
        lines: &'a [TurnLine],
        /// The platform's actor.
        actor: ActorId,
    },
}

/// What an act wrote: its lines, and its card as they left it, which a second act on the card in the same unit is given, since the unit locked the card once.
#[derive(Clone, Debug, PartialEq)]
pub struct Acted {
    /// The lines, as the store kept them.
    pub entries: Vec<Entry>,
    /// The card that it acted on, with each of its lines folded in, in their order; absent where the store holds no such card.
    pub card: Option<Card>,
}

/// What an act writes on a card, with the line (of the log) that caused it, where one did.
type Caused = (Written, Option<Seq>);

/// Decides `act` in `unit`, a unit that its caller opened, and appends what it writes: it reads the unit's time and the given facts that the command wants, decides it, appends its lines, and hands back the card as they left it. A refused command writes nothing, and its unit goes on.
///
/// Its caller has locked the card that it acts on by [`lock`](crate::lock), in the port's order, and may lock its own after the cards and before the time. A command that makes a card, a create or a split, is [`commit`](crate::commit)'s alone, which locks the card's board first. What the platform found, [`Act::Found`], and the lines of the card's turn, [`Act::Turn`], are decided by nothing, and appended as given; but on a card on a board that the policy of `judging` does not state, each is refused `bug`, as a command is, and nothing of it is written.
///
/// # Errors
///
/// The store's failure, as each call of the port says it; [`Failure::Misused`] for a command that makes a card, and for what the platform found of a link that the card does not hold live, or that is not of the kind `pull`, which writes nothing.
pub async fn act<S: Store>(
    store: &S,
    unit: S::Unit,
    judging: &Judging,
    act: Act<'_>,
) -> Result<(S::Unit, Result<Acted, Box<Refusal>>), Failure> {
    let (unit, answer) = body(store, unit, judging, act, None).await?;
    let acted = answer.map(|entries| Acted {
        card: left(act, &entries),
        entries,
    });
    Ok((unit, acted))
}

/// Returns the card that `act` acted on as `entries`, the lines that it wrote, left it: each of its lines folded into it, in their order.
fn left(act: Act<'_>, entries: &[Entry]) -> Option<Card> {
    let card = match act {
        Act::Sent {
            card,
            command: _,
            caller: _,
        } => card,
        Act::Platform {
            card,
            command: _,
            actor: _,
        }
        | Act::Found {
            card,
            found: _,
            actor: _,
        }
        | Act::Turn {
            card,
            lines: _,
            actor: _,
        } => Some(card),
    }?;
    entries
        .iter()
        .filter(|entry| entry.spot.is_some_and(|spot| spot.card == card.id))
        .fold(Some(card.clone()), evolve)
}

/// Decides `act` in `unit` and appends what it writes, as [`act`] says, with `number`, the number that the board's next card takes, where the unit has locked the board of a command that makes a card.
pub(crate) async fn body<S: Store>(
    store: &S,
    unit: S::Unit,
    judging: &Judging,
    act: Act<'_>,
    number: Option<NonZeroU32>,
) -> Result<(S::Unit, Result<Vec<Entry>, Box<Refusal>>), Failure> {
    let (unit, now) = store.now(unit).await?;
    // A command that makes a card, acted where no board was locked for it, is a misuse whatever it names.
    let number = numbered(act, number)?;
    let board = match board(judging, act) {
        Ok(board) => board,
        Err(refusal) => return Ok((unit, Err(refusal))),
    };
    let (unit, facts) = store.facts(unit, &wanted(judging, act, board)).await?;
    let written = match decided(judging, act, board, number, facts, now)? {
        Ok(written) => written,
        Err(refusal) => return Ok((unit, Err(refusal))),
    };
    let (unit, entries) = store.append(unit, &lines(judging, act, written)).await?;
    Ok((unit, Ok(entries)))
}

/// Returns the number that a card made by `act` takes: `number`, which the board's lock gave. A command that makes no card reads none, and is given the least, as is a split of a card that the store does not hold, which is refused.
///
/// # Errors
///
/// [`Failure::Misused`] for a command that makes a card where the unit has not locked its board.
fn numbered(act: Act<'_>, number: Option<NonZeroU32>) -> Result<NonZeroU32, Failure> {
    let locks_a_board = match act {
        Act::Sent {
            card,
            command,
            caller: _,
        } => match named::makes(command) {
            Makes::Card(_) => true,
            Makes::Pieces(_) => card.is_some(),
            Makes::Nothing => false,
        },
        Act::Platform {
            card: _,
            command: _,
            actor: _,
        }
        | Act::Found {
            card: _,
            found: _,
            actor: _,
        }
        | Act::Turn {
            card: _,
            lines: _,
            actor: _,
        } => false,
    };
    match (number, locks_a_board) {
        (Some(number), true | false) => Ok(number),
        (None, false) => Ok(NonZeroU32::MIN),
        (None, true) => Err(Failure::Misused(
            "`act` was given a command that makes a card, which only `commit` takes, since it locks the card's board first.",
        )),
    }
}

/// Returns what `act` writes, each with the line (of the log) that caused it, decided on `board` with `number`, the store's `facts` and the unit's time `now`, or its refusal; what the platform found, and the lines of the card's turn, are decided by nothing, and written as given. What a command writes is caused by the words that it cites, as `facts` says.
///
/// # Errors
///
/// [`Failure::Misused`] for what the platform found of a link, as [`found`] says.
fn decided(
    judging: &Judging,
    act: Act<'_>,
    board: &Board,
    number: NonZeroU32,
    facts: Facts,
    now: Time,
) -> Result<Result<Vec<Caused>, Box<Refusal>>, Failure> {
    let cause = facts.cause;
    let written = match act {
        Act::Sent {
            card,
            command,
            caller,
        } => {
            let cited = card.and_then(|card| {
                let comment = card.comments.get(&named::cites(command)?)?;
                Some(judging.author(&comment.author, &comment.via))
            });
            let given = judging.given(board, number, facts, cited);
            decide(card, command, caller, &given, now)
        }
        Act::Platform {
            card,
            command,
            actor: _,
        } => decide_platform(card, &command, &judging.given(board, number, facts, None)),
        Act::Found {
            card,
            found: pulls,
            actor: _,
        } => Ok(found(card, pulls)?),
        Act::Turn {
            card,
            lines,
            actor: _,
        } => return Ok(Ok(lines.iter().map(|line| line.on(card.id)).collect())),
    };
    Ok(written.map(|written| {
        written
            .into_iter()
            .map(|written| (written, cause))
            .collect()
    }))
}

/// Returns the line of each state of a pull that `pulls` gives, on `card`, in their order, as [`Act::Found`] says.
///
/// # Errors
///
/// [`Failure::Misused`] where a link of `pulls` is none that `card` holds live, or is not of the kind `pull`, so that none is written.
fn found(card: &Card, pulls: &[(LinkId, PullState)]) -> Result<Vec<Written>, Failure> {
    let pull = LinkKind::pull();
    let held = pulls
        .iter()
        .all(|(link, _)| card.links.get(link).is_some_and(|added| added.kind == pull));
    if !held {
        return Err(Failure::Misused(
            "What the platform found names a link that the card does not hold live, or that is not of the kind `pull`.",
        ));
    }
    Ok(pulls
        .iter()
        .map(|(link, state)| Written {
            card: card.id,
            event: match state {
                PullState::Open => Event::PullOpened(PullOpened { link: *link }),
                PullState::Merged { commit } => Event::PullMerged(PullMerged {
                    link: *link,
                    commit: commit.clone(),
                }),
                PullState::Closed => Event::PullClosed(PullClosed { link: *link }),
            },
        })
        .collect())
}

/// Returns the lines of `written`, each by `act`'s actor through its door, under `judging`'s policy.
fn lines(judging: &Judging, act: Act<'_>, written: Vec<Caused>) -> Vec<Line> {
    let (actor, via) = match act {
        Act::Sent {
            card: _,
            command: _,
            caller,
        } => (*caller.actor(), caller.via()),
        Act::Platform {
            card: _,
            command: _,
            actor,
        }
        | Act::Found {
            card: _,
            found: _,
            actor,
        }
        | Act::Turn {
            card: _,
            lines: _,
            actor,
        } => (actor, Caller::Platform { actor }.via()),
    };
    written
        .into_iter()
        .map(|(written, cause)| Line {
            card: Some(written.card),
            event: written.event,
            actor,
            via,
            policy: judging.policy,
            cause,
        })
        .collect()
}

/// Returns the board that `act` is decided on: its card's, or the one that a create puts its card on. A command to a card that the store does not hold, other than a create, is decided on the policy's first board, which its refusal does not read.
///
/// # Errors
///
/// `bad_ref` where a create's board is none that the policy states, as [`named::board`] says, and `bug` where the card is on a board that the policy that judges it does not state, or the policy states no board.
fn board<'a>(judging: &'a Judging, act: Act<'_>) -> Result<&'a Board, Box<Refusal>> {
    let card = match act {
        Act::Sent {
            card: Some(card),
            command: _,
            caller: _,
        }
        | Act::Platform {
            card,
            command: _,
            actor: _,
        }
        | Act::Found {
            card,
            found: _,
            actor: _,
        }
        | Act::Turn {
            card,
            lines: _,
            actor: _,
        } => card,
        Act::Sent {
            card: None,
            command,
            caller: _,
        } => {
            return match named::makes(command) {
                Makes::Card(create) => named::board(create, judging),
                Makes::Nothing | Makes::Pieces(_) => judging.boards.first().ok_or_else(|| {
                    Box::new(Refusal::new(Code::Bug, "The policy states no board."))
                }),
            };
        }
    };
    judging.board(&card.board).ok_or_else(|| {
        Box::new(Refusal::new(
            Code::Bug,
            &format!(
                "The card is on the board `{}`, which the policy that judges this command does not state.",
                card.board
            ),
        ))
    })
}

/// Returns the given facts that `act` wants of the store: for a create, the counts of its capped tags on `board` and the reporter of the card that it grows out of; for a command that cites words, those words on its card.
fn wanted(judging: &Judging, act: Act<'_>, board: &Board) -> Wanted {
    let (card, command) = match act {
        Act::Sent {
            card,
            command,
            caller: _,
        } => (card, command),
        Act::Platform {
            card: _,
            command: _,
            actor: _,
        }
        | Act::Found {
            card: _,
            found: _,
            actor: _,
        }
        | Act::Turn {
            card: _,
            lines: _,
            actor: _,
        } => {
            return Wanted {
                capped: None,
                from: None,
                cites: None,
            };
        }
    };
    match named::makes(command) {
        Makes::Card(create) => {
            let capped = named::capped(create, judging);
            Wanted {
                capped: (!capped.is_empty()).then(|| (board.id.clone(), capped)),
                from: create.from,
                cites: None,
            }
        }
        Makes::Nothing | Makes::Pieces(_) => Wanted {
            capped: None,
            from: None,
            cites: card.and_then(|card| Some((card.id, named::cites(command)?))),
        },
    }
}
