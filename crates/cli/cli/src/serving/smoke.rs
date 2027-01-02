// SPDX-License-Identifier: Apache-2.0
//! `smoke`: one card walked over a server that is up already, from its creation to the end of the scripted turn that a pool plays for it, each step shown by a line of the card's log, and closed at the end, whatever the end was.
//!
//! [`waits`] holds how long each step may take, and so how long the whole walk may, [`walk`] judges the card's lines, [`failure`] says why a walk failed, and [`drive`] calls the server and rests. The leaf counts no time itself: the [`Pace`] that it is handed does.

mod drive;
mod failure;
pub(crate) mod waits;
mod walk;

use std::time::Duration;

use client::{Client, Stop};
use serde_json::{Map, Value};
use wire::board::{BoardId, CardId, Create};
use wire::endpoints::number;
use wire::flow::{AttemptNumber, TurnNumber};
use wire::object::Id;
use wire::{Code, Effect, Envelope, Level, NextAction, Saying, Smoke, Unfinished};

use crate::answers::{Answer, Program, misread};
use crate::card::close::CARD_CLOSE;
use crate::card::marks::TAG;
use crate::card::{Unsent, refusing};
use crate::commands::Command;
use crate::describe::{describe, offered};
use crate::feed::page::FEED;
use crate::refused::Refused;
use crate::words::{Flag, Form, Given, Places, Unread, Written};
use drive::{Commands, Drive, Halt, Left, Over};
use walk::Walk;

/// One card walked over a server, from its creation to the end of its scripted turn.
pub(crate) const SMOKE: Command = Command {
    words: "smoke",
    says: "Walk one card over a server that is up already: create it on the board of `--board`, wait until the pool of `--pool` has played its first turn to the end, close it, and say each step as a line of the card's log shows it, which alone passes it. Give `--pool` the organisation's first pool, which takes the cards of every board, and run this only where that pool plays scripted turns, as a staging server's is made to, or that of `up` where it runs one: a pool that runs real agents would spend money on the card, whatever its board. The walk fails where another pool claims the card, where its turn loses its attempt, ends another way or spends anything, and where a step does not come within its longest wait, or within what is left of the seconds of `--within`, which all the steps before the close share. The command may last up to 110 seconds longer than `--within`, for a call under way and for the close, and up to 19 minutes with no `--within`: a caller's own limit has to be longer. It closes the card whatever the end was, a signal that stops it too. Where the card still stands open, the run was killed, or the server did not close it: close it. The token is a laptop's, of an engineer or an owner of the organisation; an automation's or a turn's is refused.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Three,
    examples: &[
        "smoke --board smoke --pool scripted",
        "smoke --board smoke --pool scripted --within 120",
    ],
    given: "and `--board` with a board's id, `--pool` with the id of the organisation's first pool, which takes the cards of every board, and at most `--within` with a whole number of seconds",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag::valued("--board").required(),
            Flag::written("--pool", POOL).required(),
            Flag::written("--within", WITHIN),
        ],
        either: None,
    },
    run: |program, given, _, say| Answer::of(&answer(program, given, say)),
};

/// A pool's id, as a word of a line, written as a tag's is.
pub(crate) const POOL: Written = Written {
    how: TAG.how,
    reads: |word| word.parse::<Id>().is_ok(),
    found: None,
};

/// How long the walk may wait for all its steps before the close, as a word of a line, which [`seconds`] reads.
const WITHIN: Written = Written {
    how: "a whole number from 1 to 4294967295",
    reads: |word| seconds(word).is_some(),
    found: None,
};

/// What to do about a server that was away for longer than a step may take: the command's own fix, since the client's names a key, which this command takes none of. The card that this walk may have left comes before another walk, since a real agent is paid for each.
const AWAY: &str = "Once the server answers, read the card's lines with `feed --card`, and close it where it stands open; where its turn had begun, make sure that the pool plays scripted turns; then run the same line again: each run walks a card of its own.";

/// Returns the time of as many seconds as `word` names in decimal digits alone, as [`number`] reads one; none where it names none, or zero.
fn seconds(word: &str) -> Option<Duration> {
    let seconds = number::<u32>(word).filter(|seconds| *seconds > 0)?;
    Some(Duration::from_secs(seconds.into()))
}

/// The part that the program hands a command that waits between its own calls, which the host fills: the time, and the signals that ask the program to end.
pub trait Pace {
    /// Takes the signals that ask the program to end, from now on, so that they end it no longer, and begins to count the time.
    ///
    /// # Errors
    ///
    /// `bug` where the machine does not hand the signals over, with what to do about it.
    fn begin(&self) -> Result<Box<dyn Timer>, Box<Refused>>;
}

/// The time of one command, counted since [`Pace::begin`].
pub trait Timer {
    /// Returns how long it has counted.
    fn passed(&self) -> Duration;

    /// Rests for `time`, or until a signal asks the program to end; once one did, every later rest is over at once.
    fn rest(&mut self, time: Duration) -> Rested;
}

/// How a rest ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rested {
    /// Its whole time passed.
    Whole,
    /// A signal asked the program to end.
    Interrupted,
}

/// What a walk is made with, all of it at hand before the first call, so that nothing of the program's own fails once the card stands.
struct Ready {
    /// The two commands.
    commands: Commands,
    /// The pool that is to claim the card's turn.
    pool: Id,
    /// How long the walk may wait for all its steps before the close, where the line says it.
    within: Option<Duration>,
    /// What counts the time.
    timer: Box<dyn Timer>,
}

/// Returns what the walk that `given` asks for is made with.
///
/// # Errors
///
/// The refusal of a turn that runs the line, before anything else; why the form does not take a value, which the program said before the leaf ran; and the refusal of a board's id that is none, of a key that the system does not give, and of a signal that the machine does not hand over, each with what to do about it.
fn ready(program: &Program<'_>, given: &Given<'_>) -> Result<Ready, Unsent> {
    if program.transport.attempt().is_some() {
        return Err(of_a_turn().into());
    }
    let value = |flag| given.value(flag).ok_or(Unread::Missing(flag));
    let board = value("--board")?.parse();
    let board = board.map_err(refusing("Give `--board` a board's id."))?;
    let pool = value("--pool")?.parse();
    let pool = pool.map_err(|_| POOL.unread("--pool"))?;
    let within = given.value("--within").map(seconds);
    if within == Some(None) {
        return Err(WITHIN.unread("--within").into());
    }
    let (created_by, closed_by) = (program.keys.fresh()?, program.keys.fresh()?);
    Ok(Ready {
        commands: Commands {
            create: opening(client::card(&created_by), board),
            created_by,
            closed_by,
        },
        pool,
        within: within.flatten(),
        timer: program.pace.begin()?,
    })
}

/// Returns the refusal of a turn that runs the line. Its fix names no other token: what a turn may not do, it leaves.
fn of_a_turn() -> Box<Refused> {
    Refused::new(
        Code::PersonOnly,
        "A turn runs this line, and it would leave open the card that `smoke` creates: a turn closes no card that it creates.",
        "Leave it: whoever runs the server walks a card themselves. Where the turn's work needs a walk, ask a person for it on the turn's card, once, and go on with what does not wait for it.",
    )
}

/// Returns the create of the walk's card, `id`, on `board`, whose words say what the card is to whoever finds it open.
fn opening(id: CardId, board: BoardId) -> Create {
    Create {
        id,
        title: "Smoke: one walk from a card's creation to the end of its turn".to_owned(),
        body: Some("`firstorder smoke` created this card to see a turn run whole on this server, and closes it itself. Where it still stands open, the run was killed, or the server did not close it: close it.".to_owned()),
        r#type: None,
        priority: None,
        tags: Vec::new(),
        board: Some(board),
        from: None,
        take: None,
        channel: None,
    }
}

/// Answers `smoke` with what its form read of the words after its own: once the walk is whole, its card, its turn and each step; or `smoke_failed`, with how far it came; or, where the server refused a call, or was away for longer than a step may take, that refusal whole. It prints the card's id beside the arguments, and offers first to close a card that may be open.
fn answer(
    program: &Program<'_>,
    given: &Given<'_>,
    say: &mut dyn FnMut(&Saying) -> bool,
) -> Envelope<Smoke> {
    let mut args = SMOKE.args(given);
    let ready = match ready(program, given) {
        Ok(ready) => ready,
        Err(Unsent::Unread(unread)) => return misread(&SMOKE, &unread),
        Err(Unsent::Refused(refused)) => return refused.envelope(&SMOKE, args, None),
    };
    let card = ready.commands.create.id;
    let drive = Drive {
        client: Client::new(program.transport),
        timer: ready.timer,
        within: ready.within,
        say,
        walk: Walk::new(card, ready.pool.clone()),
        after: None,
    };
    let Over {
        steps,
        left,
        halted,
    } = drive.over(&ready.commands);
    let id = card.to_string();
    let lines = NextAction::literal(&FEED.with(&["--card", &id]), FEED.says);
    let close = CARD_CLOSE.with(&[id.as_str(), "--how", "answer"]);
    let (closed, mut next) = match left {
        Left::Nothing => (None, Vec::new()),
        Left::Closed(line) => (line, vec![lines]),
        Left::Open => (
            None,
            vec![NextAction::literal(&close, CARD_CLOSE.says), lines],
        ),
    };
    args.insert("card".to_owned(), Value::from(id));
    match halted {
        Ok(()) => {
            let smoke = Smoke {
                card,
                turn: TurnNumber::FIRST,
                attempt: AttemptNumber::FIRST,
                pool: ready.pool,
                steps,
            };
            Envelope::answered(&SMOKE.line(), smoke, next).with_args(args)
        }
        Err(Halt::Failed(failure)) => {
            next.push(describe());
            let refused = failure.refused(&Unfinished {
                card,
                steps,
                closed,
            });
            refused.offering(&SMOKE, args, next)
        }
        Err(Halt::Refused(stop)) => passed(*stop, given, args, next),
    }
}

/// Returns the envelope of a walk that the server refused by `stop`, whole, with `next` to run first, and then the line again where it may be answered later, by [`AWAY`] as its fix.
fn passed(
    stop: Stop,
    given: &Given<'_>,
    args: Map<String, Value>,
    mut next: Vec<NextAction>,
) -> Envelope<Smoke> {
    let Stop { refusal, fix } = stop;
    let fix = if refusal.retryable() {
        Some(AWAY.to_owned())
    } else {
        fix
    };
    next.extend(offered(&refusal, Some(SMOKE.again(given))));
    Envelope::passed(&SMOKE.line(), refusal, fix, next).with_args(args)
}
