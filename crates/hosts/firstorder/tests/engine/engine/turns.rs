// SPDX-License-Identifier: Apache-2.0
//! A turn's lines, each as flow says it, written by the board in a unit of the platform's, and read by the engine as it advances the card. Here the test does by hand what a unit of the engine's does: it locks the card, folds its run, asks flow for the line of what happened, and hands the line to the board. In units of its own the engine writes the claim, that an attempt was heard to run, and the line of one that is gone, its loss or its turn's end, as it takes what arrived; and a turn's start, its stopping, its end where it is stopped or at its limit, and the card's hand-on, as it takes the card's step. Those units are in the files beside: a whole turn in `whole`, the ends that the engine decides in `stopping`, what follows the word of what ran an attempt that it has ended in `ended`, the lapse of a claim, which writes no line, in `lapsing`, what a card's pause does to its turn, asked over HTTP, in `paused`, the signature of each attempt's work order in `signed`, what a turn's start says that its kind may read in `may_read`, every order of a pool's calls, a lapse and a stop in `orders`, and what whoever asks why the card waits is told before each step in `why`.

mod ended;
mod lapsing;
mod may_read;
mod orders;
mod paused;
mod signed;
mod stopping;
mod whole;
mod why;

use board_application::{Act, Read, TurnLine, act, begin, finish, lines, lock, read_judging};
use flow_application::{Advanced, LeaseNumber, Step, Turned, Unable};
use flow_domain::{
    Afterwards, Attempt, Begin, GoneLine, KeptAttempt, Run, StopLine, Turn, claim_line, fold,
    gone_line, limit_line, start_line, stop_line,
};
use wire::Time;
use wire::access::{Classification, Kind};
use wire::board::CardId;
use wire::flow::{
    AttemptClaimed, AttemptNumber, AttemptRef, Loss, Occasion, SessionNumber, Spend, TurnNumber,
    UsdMicros,
};

use super::advance::platform;
use super::{Both, at};
pub(super) use whole::{Program, kinds};

/// What happens to a card's turn.
enum Happens {
    /// It begins, the card's first, an investigation.
    Begins,
    /// The pool `default` claims its attempt numbered so.
    Claimed(AttemptNumber),
    /// Its attempt numbered so is gone, taken so, having spent so many millionths of a US dollar.
    Gone(AttemptNumber, Loss, u64),
    /// It is stopped, its attempt that runs kept as this says.
    Stopped(Attempt),
    /// It reaches its limit.
    Ends,
}

/// Returns the spend of `n` millionths of a US dollar.
fn spend(n: u64) -> Spend {
    Spend {
        usd_micros: UsdMicros::new(n).unwrap(),
    }
}

/// Returns the attempt numbered `attempt` of a card's first turn as the store keeps it, where it is as `is` says, heard of and stopped at no time, having reported nothing.
fn kept(attempt: AttemptNumber, is: Attempt) -> KeptAttempt {
    KeptAttempt {
        attempt: AttemptRef {
            card: super::card(1),
            turn: TurnNumber::FIRST,
            attempt,
        },
        is,
        heard: None,
        stopped: None,
        spent: None,
    }
}

/// Returns the line that `happens` writes of `run`'s turn, as flow says it, given to the board.
fn line_of(run: &Run, happens: &Happens) -> Option<TurnLine> {
    let turn = TurnNumber::FIRST;
    let running = || match &run.turn {
        Turn::Running(running) => running,
        Turn::Settled(ended) => panic!("no turn runs: {ended:?}"),
    };
    match happens {
        Happens::Begins => Some(TurnLine::Started(start_line(
            &Begin {
                turn,
                session: SessionNumber::FIRST,
                kind: Kind::Investigate,
                occasion: Occasion::First,
            },
            Classification::Restricted,
        ))),
        Happens::Claimed(attempt) => claim_line(
            &run.turn,
            AttemptClaimed {
                turn,
                attempt: *attempt,
                pool: "default".parse().unwrap(),
                runner: "runner-1".parse().unwrap(),
            },
        )
        .map(TurnLine::Claimed),
        Happens::Gone(attempt, how, spent) => gone_line(
            &run.turn,
            turn,
            *attempt,
            Afterwards::Gone(*how),
            Some(&KeptAttempt {
                spent: Some(spend(*spent).usd_micros),
                ..kept(*attempt, Attempt::Started)
            }),
        )
        .map(|line| match line {
            GoneLine::Lost(lost) => TurnLine::Lost(lost),
            GoneLine::Ended(ended) => TurnLine::Ended(ended),
        }),
        Happens::Stopped(is) => {
            stop_line(running(), &kept(running().attempt, *is)).map(|line| match line {
                StopLine::Stopping(line) => TurnLine::Stopping { line, cause: None },
                StopLine::Ended(ended) => TurnLine::Ended(ended),
            })
        }
        Happens::Ends => Some(TurnLine::Ended(limit_line(running(), None))),
    }
}

impl Both {
    /// Writes on `card` the line of `happens`, where it writes one, in a unit at `seconds`, and returns the kinds that it wrote.
    async fn happened(&self, seconds: u32, card: CardId, happens: &Happens) -> Vec<&'static str> {
        let board = self.board(seconds);
        let judging = read_judging(&board, &self.access()).await.unwrap();
        let unit = begin(&board).await.unwrap();
        let (unit, read) = lock(&board, unit, card).await.unwrap();
        let held = match read {
            Some(Read::Card(held)) => held,
            other => panic!("the card does not read: {other:?}"),
        };
        let (unit, before) = lines(&board, unit, card).await.unwrap();
        let run = before.iter().fold(Run::default(), fold);
        let given: Vec<TurnLine> = line_of(&run, happens).into_iter().collect();
        let turn = Act::Turn {
            card: &held,
            lines: &given,
            actor: platform(),
        };
        let (unit, acted) = act(&board, unit, &judging, turn).await.unwrap();
        finish(&board, unit).await.unwrap();
        acted
            .unwrap()
            .entries
            .iter()
            .map(|entry| entry.event.kind())
            .collect()
    }

    /// Plays on `card` each thing that happens, at its seconds, and advances the card then for the lease numbered `lease`: returns, for each, the kinds that it wrote and what the advance answered.
    async fn played(
        &self,
        lease: LeaseNumber,
        card: CardId,
        happens: &[(u32, Happens)],
    ) -> Vec<(Vec<&'static str>, Advanced)> {
        let mut seen = Vec::new();
        for (seconds, happens) in happens {
            let wrote = self.happened(*seconds, card, happens).await;
            seen.push((wrote, self.advanced(*seconds, lease, card).await));
        }
        seen
    }
}

/// Returns the wait for a line (of the log), or for the time `until`.
const fn waits(until: Option<Time>) -> Advanced {
    Advanced::Waits { until }
}

/// A turn that is lost once and reaches its limit, its lines each as flow says it, is read by the engine as what happened left it.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s. A turn begins on it at 6 s; the pool claims its attempt 1 at 7 s, and again at 8 s; that attempt is preempted at 20 s, having spent $0.75, and is said to be gone again at 21 s; the pool claims attempt 2 at 30 s; and the turn reaches its limit at 14,407 s. The engine advances the card after each.
///
/// Expected behavior:
/// - the second claim of attempt 1 and its second loss write nothing, and each other thing writes one line: `turn.started`, `attempt.claimed`, `attempt.lost`, `attempt.claimed` and `turn.ended`;
/// - the card waits for no time until the first claim, and from then on until four hours after it;
/// - once the turn ended past its limit, the card is handed on, and the turn cost $0.75.
#[tokio::test]
async fn a_turn_lost_once_and_ended_at_its_limit_is_read_so_by_the_engine() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    let one = AttemptNumber::FIRST;
    let preempted = || Happens::Gone(one, Loss::Preempted, 750_000);

    let seen = both
        .played(
            lease,
            made,
            &[
                (6, Happens::Begins),
                (7, Happens::Claimed(one)),
                (8, Happens::Claimed(one)),
                (20, preempted()),
                (21, preempted()),
                (30, Happens::Claimed(one.next())),
                (14_407, Happens::Ends),
            ],
        )
        .await;
    let entries = both.entries(made).await;
    both.remove().await;

    let until_limit = waits(Some(at(14_407)));
    let handed_on = Advanced::Turned(Turned::HandedOn(TurnNumber::FIRST));
    assert_eq!(
        seen,
        [
            (vec!["turn.started"], waits(None)),
            (vec!["attempt.claimed"], until_limit.clone()),
            (vec![], until_limit.clone()),
            (vec!["attempt.lost"], until_limit.clone()),
            (vec![], until_limit.clone()),
            (vec!["attempt.claimed"], until_limit),
            (vec!["turn.ended"], handed_on),
        ]
    );
    let run = entries.iter().fold(Run::default(), fold);
    assert_eq!(run.spent, spend(750_000).usd_micros);
}

/// A turn that is stopped, its lines each as flow says it, is read by the engine as stopping until its attempt is gone, and is then owed again.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s. A turn begins on it at 6 s, the pool claims its attempt at 7 s, the turn is stopped at 8 s, and the attempt is gone, crashed, at 9 s. The engine advances the card after each.
///
/// Expected behavior:
/// - each writes one line: `turn.started`, `attempt.claimed`, `turn.stopping` and `turn.ended`;
/// - the card waits for no time, then, claimed and stopping alike, until four hours after the claim;
/// - once the turn ended stopped, its investigation is owed again, and the beginning of turn 2 in session 1 is left, since the organisation has no pool.
#[tokio::test]
async fn a_turn_stopped_once_claimed_is_read_so_by_the_engine() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    let one = AttemptNumber::FIRST;

    let seen = both
        .played(
            lease,
            made,
            &[
                (6, Happens::Begins),
                (7, Happens::Claimed(one)),
                (8, Happens::Stopped(Attempt::Claimed)),
                (9, Happens::Gone(one, Loss::Crashed, 0)),
            ],
        )
        .await;
    both.remove().await;

    let until_limit = waits(Some(at(14_407)));
    let again = Advanced::Left {
        step: Step::Begin(Begin {
            turn: TurnNumber::FIRST.next(),
            session: SessionNumber::FIRST,
            kind: Kind::Investigate,
            occasion: Occasion::First,
        }),
        why: Unable::NoPool,
    };
    assert_eq!(
        seen,
        [
            (vec!["turn.started"], waits(None)),
            (vec!["attempt.claimed"], until_limit.clone()),
            (vec!["turn.stopping"], until_limit),
            (vec!["turn.ended"], again),
        ]
    );
}
