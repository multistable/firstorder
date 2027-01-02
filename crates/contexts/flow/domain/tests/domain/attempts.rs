// SPDX-License-Identifier: Apache-2.0
//! Law 21: what the program learns of an attempt moves it as the table of an attempt says, and two attempts of one turn never run at once, whatever the order of claims, lapses, returns, calls and stops.

mod claims;
mod live;
mod pools;
mod queue;

use std::collections::BTreeSet;

use firstorder_flow_domain::{
    AfterLoss, Afterwards, Attempt, Listing, Phase, Running, Turn, judge_loss,
};
use proptest::prelude::*;
use wire::access::Kind;
use wire::flow::{Ending, Loss, ReturnedLoss};
use wire::log::Event;

use crate::fixtures::{ended, folded, lost, started, stopping};

/// Where an attempt is, with its turn's phase, in the order of the table's rows.
const ROWS: [(Attempt, Phase); 5] = [
    (Attempt::Offered, Phase::Going),
    (Attempt::Claimed, Phase::Going),
    (Attempt::Started, Phase::Going),
    (Attempt::Leaving, Phase::Going),
    (Attempt::Leaving, Phase::Stopping),
];

/// Returns what each of the table's seven columns makes of `attempt`, while its turn is in `phase`, in its order: a claim; that it started; a stop; a lapse; a return, crashed; a call that does not name it, where none listed it; and one where a call listed it.
fn columns((attempt, phase): (Attempt, Phase)) -> [Afterwards; 7] {
    [
        attempt.claimed(),
        attempt.started(),
        attempt.stopped(),
        attempt.lapsed(),
        attempt.returned(ReturnedLoss::Crashed),
        attempt.not_named(Listing::Unlisted, phase),
        attempt.not_named(Listing::Listed, phase),
    ]
}

/// Each place of an attempt meets each thing that the program learns of it as the table of an attempt says.
///
/// Scenario: an attempt in each of the four places, offered, claimed, started and leaving, the last both while its turn goes on and while it is stopping, is given in turn a claim, that it started, a stop, the lapse of its claim, a return by its runner (of a pool) as crashed, and a call of its pool that does not name it, once where no call listed it and once where one did.
///
/// Expected behavior:
/// - an attempt still offered is claimed, started or withdrawn (of an offer), and nothing else changes it;
/// - a claimed attempt is started, asked to leave by a stop or a lapse, gone as returned, handed out again where never listed, and gone, vanished, where listed;
/// - a started attempt is moved as a claimed one is, but stays started when it is heard to run again, and is gone, vanished, where a call does not name it, whether or not one listed it;
/// - a leaving attempt stays leaving, but for a return, which makes it gone as returned, and a call that does not name it, which makes it gone, lapsed, while its turn goes on, and ends its turn, stopped, while it is stopping.
#[test]
fn each_attempt_meets_what_the_program_learns_of_it_as_its_table_says() {
    let is = Afterwards::Is;
    let expected = [
        [
            is(Attempt::Claimed),
            is(Attempt::Started),
            Afterwards::Withdrawn,
            is(Attempt::Offered),
            is(Attempt::Offered),
            is(Attempt::Offered),
            is(Attempt::Offered),
        ],
        [
            is(Attempt::Claimed),
            is(Attempt::Started),
            is(Attempt::Leaving),
            is(Attempt::Leaving),
            Afterwards::Gone(Loss::Crashed),
            Afterwards::HandedAgain,
            Afterwards::Gone(Loss::Vanished),
        ],
        [
            is(Attempt::Started),
            is(Attempt::Started),
            is(Attempt::Leaving),
            is(Attempt::Leaving),
            Afterwards::Gone(Loss::Crashed),
            Afterwards::Gone(Loss::Vanished),
            Afterwards::Gone(Loss::Vanished),
        ],
        [
            is(Attempt::Leaving),
            is(Attempt::Leaving),
            is(Attempt::Leaving),
            is(Attempt::Leaving),
            Afterwards::Gone(Loss::Crashed),
            Afterwards::Gone(Loss::Lapsed),
            Afterwards::Gone(Loss::Lapsed),
        ],
        [
            is(Attempt::Leaving),
            is(Attempt::Leaving),
            is(Attempt::Leaving),
            is(Attempt::Leaving),
            Afterwards::Gone(Loss::Crashed),
            Afterwards::Stopped,
            Afterwards::Stopped,
        ],
    ];

    for (row, cells) in ROWS.into_iter().zip(expected) {
        assert_eq!(columns(row), cells, "{row:?}");
    }
}

/// What the answer to a call asks of the pool: the attempt whose Job is to go, where one is, and the attempts handed out, whose Jobs it starts after.
type Asks = (Option<u32>, Vec<u32>);

/// One thing that happens, in the program or in the pool, to the one turn of a model.
#[derive(Clone, Copy, Debug)]
enum Happens {
    /// A runner (of a pool) calls: it names every attempt whose Job stands, and the answer to the pool's call before, where it has not reached the pool, never will.
    Call,
    /// The answer to the pool's last call reaches it.
    Arrives,
    /// The attempt that runs is heard to run, where its pod lives.
    Heard,
    /// The program finds the claim of its attempt lapsed.
    Lapses,
    /// The program stops the turn.
    Stops,
    /// The pod of the attempt that runs ends as `how` says, and its runner (of a pool) removes its Job and returns it.
    Dies(ReturnedLoss),
    /// The Job of the attempt that runs goes, with no word.
    Vanishes,
}

/// Returns any one thing that happens.
fn happens() -> impl Strategy<Value = Happens> {
    prop_oneof![
        Just(Happens::Call),
        Just(Happens::Arrives),
        Just(Happens::Heard),
        Just(Happens::Lapses),
        Just(Happens::Stops),
        prop_oneof![
            Just(ReturnedLoss::NeverStarted),
            Just(ReturnedLoss::Crashed),
            Just(ReturnedLoss::Preempted),
            Just(ReturnedLoss::Unreachable),
        ]
        .prop_map(Happens::Dies),
        Just(Happens::Vanishes),
    ]
}

/// A model of one turn: the program's side, by the flow's rules, and a pool that keeps its protocol, whose Jobs are named by their attempt, each with a pod that lives until its Job is removed. The answer to a call reaches the pool at any moment before the pool's next call, or never.
struct Model {
    /// The turn's log, as the program wrote it.
    log: Vec<Event>,
    /// The number of the turn's attempt that runs.
    a: u32,
    /// Where the program has that attempt, and whether a call of its pool listed it; none once the turn ended.
    is: Option<(Attempt, Listing)>,
    /// The attempts that the program hands out in a call's answer.
    handed: Vec<u32>,
    /// The attempts whose Job stands in the pool, its pod living.
    jobs: BTreeSet<u32>,
    /// What the answer to the pool's last call asks of it, until it reaches the pool.
    answer: Option<Asks>,
}

impl Model {
    /// Returns a model whose turn has just started, its first attempt offered.
    fn new() -> Self {
        Self {
            log: vec![started(1, 1, Kind::Build)],
            a: 1,
            is: Some((Attempt::Offered, Listing::Unlisted)),
            handed: Vec::new(),
            jobs: BTreeSet::new(),
            answer: None,
        }
    }

    /// Returns the turn that runs, as its log folds.
    fn running(&self) -> Running {
        match folded(&self.log).turn {
            Turn::Running(running) => running,
            Turn::Settled(ended) => panic!("no turn runs: {ended:?}"),
        }
    }

    /// Takes what `afterwards` says of the attempt that runs, as the program does: it writes a loss, and offers the next attempt, only where the attempt is gone.
    fn take(&mut self, afterwards: Afterwards) {
        let Some((_, listing)) = self.is else { return };
        match afterwards {
            Afterwards::Is(attempt) => self.is = Some((attempt, listing)),
            Afterwards::HandedAgain => self.handed.push(self.a),
            Afterwards::Withdrawn | Afterwards::Stopped => self.end(),
            Afterwards::Gone(how) => match judge_loss(&self.running(), how) {
                AfterLoss::GoesOn => {
                    self.log.push(lost(1, self.a, how));
                    self.a += 1;
                    self.is = Some((Attempt::Offered, Listing::Unlisted));
                }
                AfterLoss::Ends(_) => self.end(),
            },
        }
    }

    /// Ends the turn, by the attempt that runs.
    fn end(&mut self) {
        self.log.push(ended(1, self.a, Ending::Stopped));
        self.is = None;
    }

    /// Takes what `learnt` makes of the attempt that runs, where one runs.
    fn with(&mut self, learnt: impl Fn(Attempt) -> Afterwards) {
        if let Some((attempt, _)) = self.is {
            self.take(learnt(attempt));
        }
    }

    /// Plays `happens`, on the program's side and the pool's.
    fn play(&mut self, happens: Happens) {
        let runs = self.is.is_some();
        match happens {
            Happens::Call => self.call(),
            Happens::Arrives => {
                if let Some((leaving, handed)) = self.answer.take() {
                    if let Some(a) = leaving {
                        self.jobs.remove(&a);
                    }
                    self.jobs.extend(handed);
                }
            }
            Happens::Heard => {
                if runs && self.jobs.contains(&self.a) {
                    self.with(Attempt::started);
                }
            }
            Happens::Lapses => self.with(Attempt::lapsed),
            Happens::Stops => {
                if runs && self.running().phase == Phase::Going {
                    self.log.push(stopping(1, self.a));
                    self.with(Attempt::stopped);
                }
            }
            Happens::Dies(how) => {
                if runs && self.jobs.remove(&self.a) {
                    self.with(|attempt| attempt.returned(how));
                }
            }
            Happens::Vanishes => {
                if runs {
                    self.jobs.remove(&self.a);
                }
            }
        }
    }

    /// Plays one call of a runner (of a pool): the answer to the call before, where it has not reached the pool, never will; the call names the Jobs that stand; and the program takes what the naming says, hands out what it offers, and asks a leaving attempt to go, in an answer that the pool has yet to get.
    fn call(&mut self) {
        self.answer = None;
        self.handed.clear();
        if let Some((attempt, listing)) = self.is {
            if self.jobs.contains(&self.a) {
                self.is = Some((attempt, Listing::Listed));
            } else {
                let phase = self.running().phase;
                self.take(attempt.not_named(listing, phase));
            }
        }
        let mut leaving = None;
        if let Some((attempt, _)) = self.is {
            match attempt {
                Attempt::Offered => {
                    self.with(Attempt::claimed);
                    self.handed.push(self.a);
                }
                Attempt::Leaving => leaving = Some(self.a),
                Attempt::Claimed | Attempt::Started => {}
            }
        }
        self.answer = Some((leaving, self.handed.clone()));
    }
}

proptest! {
    /// Two attempts of one turn never run at once, whatever the order of claims, answers lost, lapses, returns, calls and stops, where each answer reaches the pool before the pool's next call or never, as a pool keeps.
    ///
    /// Scenario: a turn starts; then up to 60 things happen in any order: a runner (of a pool) calls; the answer to the pool's last call reaches it, at any moment before the pool's next call, or never; the attempt is heard to run; its claim lapses; the turn is stopped; the attempt's pod ends, never started, crashed, preempted or unable to reach the program, and is returned; or its Job goes with no word. The program offers the turn's next attempt only once the one before is gone.
    ///
    /// Expected behavior:
    /// - after each thing that happens, at most one pod of the turn lives.
    #[test]
    fn two_attempts_of_one_turn_never_run_at_once(all in prop::collection::vec(happens(), 0..60)) {
        let mut model = Model::new();
        for happens in all {
            model.play(happens);
            prop_assert!(model.jobs.len() <= 1, "pods of attempts {:?} live after {happens:?}", model.jobs);
        }
    }
}
