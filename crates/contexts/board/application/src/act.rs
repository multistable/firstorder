// SPDX-License-Identifier: Apache-2.0
//! The platform's acts on a card, with no key, over a unit that a context above opened and locked: its own commands, and what it found of a card's pulls, the lines of a card's turn and the line of an effect that keeps failing, which flow gives, and which are appended undecided. Beside them, the body of a unit, which a commit shares: it reads the time and the given facts, decides and appends.

pub(crate) mod permitted;
mod turn;

use std::num::NonZeroU32;

use board_domain::{Card, Given, Written, decide, decide_platform, evolve};
use board_ports::{Facts, Failure, Line, Store, Wanted};
use wire::access::Caller;
use wire::board::{ActorId, LinkId, LinkKind, PlatformCommand, Seq, Via};
use wire::flow::{EffectFailed, PullClosed, PullMerged, PullOpened};
use wire::landing::PullState;
use wire::log::Entry;
use wire::log::Event;
use wire::policy::Board;
use wire::{Code, Refusal, Time};

use crate::judging::Judging;
use crate::named::{self, Makes};

use permitted::Permitted;
pub use turn::TurnLine;

/// What the platform acts on a card, in a unit that a context above opened. Each is the program's own act, which no check (of a permission) judges. It holds no command that a caller sends, which [`commit`](crate::commit) alone takes, so an act that carries one cannot be written. Of these two, the first compiles, since it is what the platform found, and the second, which carries the command, is refused:
///
/// ```
/// use firstorder_board_application::{Act, Card};
/// use wire::access::Caller;
/// use wire::board::Command;
///
/// fn acted<'a>(card: Option<&'a Card>, command: &'a Command, caller: &'a Caller) -> Act<'a> {
///     Act::Found { card: card.unwrap(), found: &[], actor: *caller.actor() }
/// }
/// ```
///
/// ```compile_fail,E0599
/// use firstorder_board_application::{Act, Card};
/// use wire::access::Caller;
/// use wire::board::Command;
///
/// fn acted<'a>(card: Option<&'a Card>, command: &'a Command, caller: &'a Caller) -> Act<'a> {
///     Act::Sent { card, command, caller }
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub enum Act<'a> {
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
    /// The lines of the card's turn that flow gives, its hand-on once the turn has ended among them, to `card` as the caller's lock read it, or as the unit's last act on it left it, made by the platform's actor. They are no command, and nothing decides them: each is written as given, in the order given, whether or not the policy states the card's board.
    Turn {
        /// The card, as the lock read it or the last act left it.
        card: &'a Card,
        /// The lines, in the order that they are written in.
        lines: &'a [TurnLine],
        /// The platform's actor.
        actor: ActorId,
    },
    /// The line of an effect, an act that the program owes outside for the card, whose tries have failed for an hour, to `card` as the caller's lock read it, or as the unit's last act on it left it, made by the platform's actor. It is no command, and nothing decides it: it is written as given, whether or not the policy states the card's board. It is no [`TurnLine`], since those say what became of the card's turn, and a card owes an effect whether or not a turn of it runs.
    EffectFailed {
        /// The card, as the lock read it or the last act left it.
        card: &'a Card,
        /// What the line says.
        failed: &'a EffectFailed,
        /// The platform's actor.
        actor: ActorId,
    },
}

impl<'a> Act<'a> {
    /// Returns the card that the platform acts on, and the platform's actor.
    const fn on(self) -> (&'a Card, ActorId) {
        match self {
            Self::Platform {
                card,
                command: _,
                actor,
            }
            | Self::Found {
                card,
                found: _,
                actor,
            }
            | Self::Turn {
                card,
                lines: _,
                actor,
            }
            | Self::EffectFailed {
                card,
                failed: _,
                actor,
            } => (card, actor),
        }
    }
}

/// What a unit's body decides, or writes as given.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Acting<'a> {
    /// A command that access's check permitted its caller. [`commit`](crate::commit) alone acts one.
    Command(Permitted<'a>),
    /// What the platform does on `card` by its actor.
    Own {
        /// The card, as [`Act`] gives it.
        card: &'a Card,
        /// What it does.
        own: Own<'a>,
        /// The platform's actor.
        actor: ActorId,
    },
}

/// What the platform does on a card, that the policy which judges it is to state the card's board for.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own<'a> {
    /// One of its own commands, as [`Act::Platform`] says.
    Command(PlatformCommand),
    /// What it found of the card's pulls, as [`Act::Found`] says.
    Found(&'a [(LinkId, PullState)]),
}

/// What an act wrote: its lines, and its card as they left it, which a second act on the card in the same unit is given, since the unit locked the card once.
#[derive(Clone, Debug, PartialEq)]
pub struct Acted {
    /// The lines, as the store kept them.
    pub entries: Vec<Entry>,
    /// The card that it acted on, with each of its lines folded in, in their order; absent where they fold to none.
    pub card: Option<Card>,
}

/// What an act writes on a card, with the line (of the log) that caused it, where one did.
type Caused = (Written, Option<Seq>);

/// Decides `act` in `unit`, a unit that its caller opened, and appends what it writes: it reads the unit's time, decides it, appends its lines, and hands back the card as they left it. A refused act writes nothing, and its unit goes on.
///
/// Its caller has locked the card that it acts on by [`lock`](crate::lock), in the port's order, and may lock its own after the cards and before the time. What the platform found, [`Act::Found`], the lines of the card's turn, [`Act::Turn`], and the line of an effect that keeps failing, [`Act::EffectFailed`], are decided by nothing, and appended as given. On a card on a board that the policy of `judging` does not state, the platform's command is refused `bug`, and so is what it found, and nothing of either is written; the lines of the card's turn and of an effect are written there too, since they say what happened, and need nothing of the board.
///
/// # Errors
///
/// The store's failure, as each call of the port says it; [`Failure::Misused`] for what the platform found of a link that the card does not hold live, or that is not of the kind `pull`, which writes nothing.
pub async fn act<S: Store>(
    store: &S,
    unit: S::Unit,
    judging: &Judging,
    act: Act<'_>,
) -> Result<(S::Unit, Result<Acted, Box<Refusal>>), Failure> {
    let (card, actor) = act.on();
    let own = match act {
        Act::Platform {
            card: _,
            command,
            actor: _,
        } => Own::Command(command),
        Act::Found {
            card: _,
            found,
            actor: _,
        } => Own::Found(found),
        Act::Turn {
            card: _,
            lines,
            actor: _,
        } => {
            let given = lines.iter().map(|line| line.on(card.id)).collect();
            let (unit, entries) = as_given(store, unit, judging, actor, given).await?;
            return Ok((unit, Ok(acted(card, entries))));
        }
        Act::EffectFailed {
            card: _,
            failed,
            actor: _,
        } => {
            let given = Written {
                card: card.id,
                event: Event::EffectFailed(failed.clone()),
            };
            let given = vec![(given, None)];
            let (unit, entries) = as_given(store, unit, judging, actor, given).await?;
            return Ok((unit, Ok(acted(card, entries))));
        }
    };
    let acting = Acting::Own { card, own, actor };
    let (unit, answer) = body(store, unit, judging, acting, None).await?;
    Ok((unit, answer.map(|entries| acted(card, entries))))
}

/// Appends `given` in `unit`, each line as it is and in their order, by `actor`, the platform's, and returns them as the store kept them. Nothing decides them, and `judging` gives them the policy's number alone.
///
/// # Errors
///
/// The store's failure, as each call of the port says it.
async fn as_given<S: Store>(
    store: &S,
    unit: S::Unit,
    judging: &Judging,
    actor: ActorId,
    given: Vec<Caused>,
) -> Result<(S::Unit, Vec<Entry>), Failure> {
    let (unit, _) = store.now(unit).await?;
    let lines = written(judging, platforms(actor), given);
    store.append(unit, &lines).await
}

/// Returns what an act on `card` that wrote `entries` hands back: them, and the card with each of its lines folded in, in their order.
fn acted(card: &Card, entries: Vec<Entry>) -> Acted {
    let left = entries
        .iter()
        .filter(|entry| entry.spot.is_some_and(|spot| spot.card == card.id))
        .fold(Some(card.clone()), evolve);
    Acted {
        entries,
        card: left,
    }
}

/// Decides `acting` in `unit` and appends what it writes, as [`act`] says, reading first the given facts that it wants. `number` is the number that the board's next card takes, which its caller gives where it locked the board of a command that makes a card. What makes no card reads none, and is given the least, as is a split of a card that the store does not hold, which is refused.
pub(crate) async fn body<S: Store>(
    store: &S,
    unit: S::Unit,
    judging: &Judging,
    acting: Acting<'_>,
    number: Option<NonZeroU32>,
) -> Result<(S::Unit, Result<Vec<Entry>, Box<Refusal>>), Failure> {
    let (unit, now) = store.now(unit).await?;
    let number = number.unwrap_or(NonZeroU32::MIN);
    let board = match board(judging, acting) {
        Ok(board) => board,
        Err(refusal) => return Ok((unit, Err(refusal))),
    };
    let (unit, facts) = store.facts(unit, &wanted(judging, acting, board)).await?;
    let decided = match decided(judging, acting, board, number, facts, now)? {
        Ok(decided) => decided,
        Err(refusal) => return Ok((unit, Err(refusal))),
    };
    let lines = written(judging, by(acting), decided);
    let (unit, entries) = store.append(unit, &lines).await?;
    Ok((unit, Ok(entries)))
}

/// Returns what `acting` writes, each with the line (of the log) that caused it, decided on `board` with `number`, the store's `facts` and the unit's time `now`, or its refusal; what the platform found is decided by nothing, and written as given. What a command writes is caused by the words that it cites, as `facts` says, and else, where a turn sent it, by the line that the turn began by.
///
/// # Errors
///
/// [`Failure::Misused`] for what the platform found of a link, as [`found`] says.
fn decided(
    judging: &Judging,
    acting: Acting<'_>,
    board: &Board,
    number: NonZeroU32,
    facts: Facts,
    now: Time,
) -> Result<Result<Vec<Caused>, Box<Refusal>>, Failure> {
    let cause = facts.cause.or_else(|| match acting {
        Acting::Command(permitted) => permitted.began(),
        Acting::Own {
            card: _,
            own: _,
            actor: _,
        } => None,
    });
    let written = match acting {
        Acting::Command(permitted) => {
            let (card, command, caller) = permitted.parts();
            let given = Given {
                turns_card: permitted.turns_card(),
                ..judging.given(board, number, facts, permitted.cited(judging))
            };
            decide(card, command, caller, &given, now)
        }
        Acting::Own {
            card,
            own: Own::Command(command),
            actor: _,
        } => decide_platform(card, &command, &judging.given(board, number, facts, None)),
        Acting::Own {
            card,
            own: Own::Found(pulls),
            actor: _,
        } => Ok(found(card, pulls)?),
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

/// Returns the actor of `acting`, and the door that it acts through.
fn by(acting: Acting<'_>) -> (ActorId, Via) {
    match acting {
        Acting::Command(permitted) => {
            let (_, _, caller) = permitted.parts();
            (*caller.actor(), caller.via())
        }
        Acting::Own {
            card: _,
            own: _,
            actor,
        } => platforms(actor),
    }
}

/// Returns `actor`, the platform's, and the door that the platform acts through.
fn platforms(actor: ActorId) -> (ActorId, Via) {
    (actor, Caller::Platform { actor }.via())
}

/// Returns the lines that write `caused`, each by the actor and through the door of `by`, under `judging`'s policy.
fn written(judging: &Judging, by: (ActorId, Via), caused: Vec<Caused>) -> Vec<Line> {
    let (actor, via) = by;
    caused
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

/// Returns the board that `acting` is decided on: its card's, or the one that a create puts its card on. A command to a card that the store does not hold, other than a create, is decided on the policy's first board, which its refusal does not read.
///
/// # Errors
///
/// `bad_ref` where a create's board is none that the policy states, as [`named::board`] says, and `bug` where the card is on a board that the policy that judges it does not state, or the policy states no board. Its sentence says which was judged, a command that a caller sent or the platform's own act.
fn board<'a>(judging: &'a Judging, acting: Acting<'_>) -> Result<&'a Board, Box<Refusal>> {
    let (card, judged) = match acting {
        Acting::Own {
            card,
            own: _,
            actor: _,
        } => (card, "this act of the platform's"),
        Acting::Command(permitted) => match permitted.parts() {
            (Some(card), _, _) => (card, "this command"),
            (None, command, _) => {
                return match named::makes(command) {
                    Makes::Card(create) => named::board(create, judging),
                    Makes::Nothing | Makes::Pieces(_) => judging.boards.first().ok_or_else(|| {
                        Box::new(Refusal::new(Code::Bug, "The policy states no board."))
                    }),
                };
            }
        },
    };
    judging.board(&card.board).ok_or_else(|| {
        Box::new(Refusal::new(
            Code::Bug,
            &format!(
                "The card is on the board `{}`, which the policy that judges {judged} does not state.",
                card.board
            ),
        ))
    })
}

/// Returns the given facts that `acting` wants of the store: for a create, the counts of its capped tags on `board` and the reporter of the card that it grows out of, where its caller reads that card; for a command that cites words, those words on its card; and none for the platform's own act.
fn wanted(judging: &Judging, acting: Acting<'_>, board: &Board) -> Wanted {
    let permitted = match acting {
        Acting::Command(permitted) => permitted,
        Acting::Own {
            card: _,
            own: _,
            actor: _,
        } => {
            return Wanted {
                capped: None,
                from: None,
                cites: None,
            };
        }
    };
    let (card, command, _) = permitted.parts();
    match named::makes(command) {
        Makes::Card(create) => {
            let capped = named::capped(create, judging);
            Wanted {
                capped: (!capped.is_empty()).then(|| (board.id.clone(), capped)),
                from: permitted.from(),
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
