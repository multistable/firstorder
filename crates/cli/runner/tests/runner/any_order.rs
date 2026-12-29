// SPDX-License-Identifier: Apache-2.0
//! A pool's runners over any order of what can happen to them: two attempts of one turn never run at once, and no attempt is started twice.

use firstorder_runner::testing::{Act, Fault, LauncherInMemory, Play, ProgramOfAPool};
use firstorder_runner::{ProgramCalls as _, Runner, Unanswered, suite};
use proptest::prelude::*;
use proptest::sample::Index;
use wire::flow::{AttemptNumber, AttemptRef, RegisterCall, ReturnedLoss};

use crate::made::{attempt, last_time, runner};

/// One of the two cards of a model.
#[derive(Clone, Copy, Debug)]
enum Which {
    /// Card 1.
    One,
    /// Card 2.
    Two,
}

/// Which of a pool's two last runners goes round.
#[derive(Clone, Copy, Debug)]
enum Who {
    /// The one that registered last.
    Active,
    /// The one before it.
    Replaced,
}

/// What a launcher fails at, of whichever attempts the pool has been offered.
#[derive(Clone, Copy, Debug)]
enum FailsAt {
    /// Reading what the pool holds.
    Reading,
    /// Starting any attempt of the card.
    Starting(Which),
    /// Removing any attempt of the card.
    Removing(Which),
}

/// One thing that happens to a pool.
#[derive(Clone, Debug)]
enum Happens {
    /// A runner goes round, and these become of its first calls, one each; a call after them is answered.
    Round(Who, Vec<Play>),
    /// The turn of the card's attempt is stopped.
    Stops(Which),
    /// The claim of the card's attempt lapses.
    Lapses(Which),
    /// What runs of the card's attempt ends by itself, lost as this says, or well.
    Ends(Which, Option<ReturnedLoss>),
    /// A new runner, which knows nothing, registers in the place of the last.
    Restarts,
    /// The program acts on one of the calls that nothing answered and that it has not acted on yet, whichever the index says. Nothing, where there is none.
    ActsLate(Index),
    /// The launcher fails at these from now on, and at nothing else.
    Fails(Vec<FailsAt>),
}

/// Returns either card.
fn which() -> impl Strategy<Value = Which> {
    prop_oneof![Just(Which::One), Just(Which::Two)]
}

/// Returns anything that becomes of a call: it is answered, made twice, lost, or its answer is, or, more often than each other, the program is yet to act on it.
fn play() -> impl Strategy<Value = Play> {
    prop_oneof![
        2 => Just(Play::Answer),
        1 => Just(Play::Repeat),
        1 => Just(Play::LoseTheAnswer),
        1 => Just(Play::Return(Err(Unanswered::Away))),
        3 => Just(Play::ActLate),
    ]
}

/// Returns any end of an attempt: well, or lost in each of the four ways.
fn end() -> impl Strategy<Value = Option<ReturnedLoss>> {
    prop_oneof![
        Just(None),
        Just(Some(ReturnedLoss::NeverStarted)),
        Just(Some(ReturnedLoss::Crashed)),
        Just(Some(ReturnedLoss::Preempted)),
        Just(Some(ReturnedLoss::Unreachable)),
    ]
}

/// Returns any one thing that happens, a round more often than each other.
fn happens() -> impl Strategy<Value = Happens> {
    let who = prop_oneof![4 => Just(Who::Active), 1 => Just(Who::Replaced)];
    let fails = prop_oneof![
        1 => Just(FailsAt::Reading),
        1 => which().prop_map(FailsAt::Starting),
        3 => which().prop_map(FailsAt::Removing),
    ];
    prop_oneof![
        6 => (who, prop::collection::vec(play(), 0..4)).prop_map(|(who, plays)| Happens::Round(who, plays)),
        1 => which().prop_map(Happens::Stops),
        1 => which().prop_map(Happens::Lapses),
        2 => (which(), end()).prop_map(|(which, end)| Happens::Ends(which, end)),
        1 => Just(Happens::Restarts),
        3 => any::<Index>().prop_map(Happens::ActsLate),
        3 => prop::collection::vec(fails, 0..3).prop_map(Happens::Fails),
    ]
}

/// A card of the model: the attempts that the program offered of it, one after another.
struct Card {
    /// Every attempt that was offered, the last the one that the program has not seen gone.
    offered: Vec<AttemptRef>,
    /// Whether the turn of the last was stopped.
    stopped: bool,
}

/// A program, its pool and the pool's two last runners. The program offers a card's next attempt only once the one before is gone, as it does: of the same turn, or, where that one was stopped, of the next.
struct Model {
    /// The program.
    program: ProgramOfAPool,
    /// The pool's launcher.
    launcher: LauncherInMemory,
    /// The runner that registered last, and the one before it.
    runners: [Runner; 2],
    /// How many runners there were.
    count: u32,
    /// Card 1 and card 2.
    cards: [Card; 2],
    /// Each attempt that a round started while another of its card ran.
    beside: Vec<AttemptRef>,
}

impl Model {
    /// Returns a pool that holds nothing, with a runner that registered, and the first attempt of each card offered.
    fn new() -> Self {
        let program = ProgramOfAPool::new(runner().id);
        let cards = [1, 2].map(|card| {
            program.offer(suite::claim(attempt(card)));
            Card {
                offered: vec![attempt(card)],
                stopped: false,
            }
        });
        Self {
            program,
            launcher: LauncherInMemory::default(),
            runners: [runner(), runner()],
            count: 1,
            cards,
            beside: Vec::new(),
        }
    }

    /// Returns the card that `which` says.
    const fn card(&mut self, which: Which) -> &mut Card {
        let [one, two] = &mut self.cards;
        match which {
            Which::One => one,
            Which::Two => two,
        }
    }

    /// Returns the attempt of the card that was offered last.
    fn last(&mut self, which: Which) -> AttemptRef {
        *self.card(which).offered.last().unwrap()
    }

    /// Plays `happens`, and then offers the next attempt of each card whose last is gone.
    fn play(&mut self, happens: Happens) {
        match happens {
            Happens::Round(who, plays) => {
                self.program.play(plays);
                let running = self.running().concat();
                let done = self.launcher.acts().len();
                let [active, replaced] = &self.runners;
                let runner = match who {
                    Who::Active => active,
                    Who::Replaced => replaced,
                };
                let _ = runner.round(&self.program, &self.launcher, last_time);
                self.program.play(Vec::new());
                self.watch(running, done);
            }
            Happens::Stops(which) => {
                let last = self.last(which);
                self.program.stop(last);
                self.card(which).stopped = true;
            }
            Happens::Lapses(which) => {
                let last = self.last(which);
                self.program.lapse(last);
            }
            Happens::Ends(which, None) => {
                let last = self.last(which);
                self.launcher.end(last);
            }
            Happens::Ends(which, Some(how)) => {
                let last = self.last(which);
                self.launcher.lose(last, how);
            }
            Happens::Restarts => self.restart(),
            Happens::ActsLate(which) => {
                let late = self.program.late();
                if late > 0 {
                    self.program.act_late(which.index(late));
                }
            }
            Happens::Fails(at) => self.fail(at),
        }
        for card in &mut self.cards {
            let last = *card.offered.last().unwrap();
            if self.program.gone(last) {
                let next = if card.stopped {
                    AttemptRef {
                        turn: last.turn.next(),
                        attempt: AttemptNumber::FIRST,
                        ..last
                    }
                } else {
                    AttemptRef {
                        attempt: last.attempt.next(),
                        ..last
                    }
                };
                self.program.offer(suite::claim(next));
                card.offered.push(next);
                card.stopped = false;
            }
        }
    }

    /// Follows what the launcher did in a round, after its first `done` acts, from the attempts that ran before it, `running`, and keeps each that it started while another of its card ran.
    fn watch(&mut self, mut running: Vec<AttemptRef>, done: usize) {
        for act in self.launcher.acts().split_off(done) {
            match act {
                Act::Started(claim) => {
                    let new = claim.attempt_ref();
                    if running.iter().any(|one| one.card == new.card) {
                        self.beside.push(new);
                    }
                    running.push(new);
                }
                Act::Removed(gone) => running.retain(|one| *one != gone),
            }
        }
    }

    /// Registers a new runner, of an id of its own, in the place of the last.
    fn restart(&mut self) {
        self.count += 1;
        let new = Runner {
            id: format!("runner-{}", self.count).parse().unwrap(),
            ..runner()
        };
        self.program
            .register(&RegisterCall {
                runner: new.id.clone(),
                version: new.version.clone(),
                build: new.build.clone(),
            })
            .unwrap();
        self.runners.swap(0, 1);
        self.runners[0] = new;
    }

    /// Makes the launcher fail at `all`, for every attempt offered so far of the card that each names.
    fn fail(&mut self, all: Vec<FailsAt>) {
        let mut faults = Vec::new();
        for at in all {
            match at {
                FailsAt::Reading => faults.push(Fault::Reading),
                FailsAt::Starting(which) => {
                    faults.extend(
                        self.card(which)
                            .offered
                            .iter()
                            .copied()
                            .map(Fault::Starting),
                    );
                }
                FailsAt::Removing(which) => {
                    faults.extend(
                        self.card(which)
                            .offered
                            .iter()
                            .copied()
                            .map(Fault::Removing),
                    );
                }
            }
        }
        self.launcher.fail_at(faults);
    }

    /// Returns the attempts of each card of which something runs.
    fn running(&self) -> [Vec<AttemptRef>; 2] {
        self.cards.each_ref().map(|card| {
            let offered = card.offered.iter().copied();
            offered.filter(|one| self.launcher.runs(*one)).collect()
        })
    }

    /// Returns every attempt that was started, once for each time.
    fn started(&self) -> Vec<AttemptRef> {
        self.launcher
            .acts()
            .into_iter()
            .filter_map(|act| match act {
                Act::Started(claim) => Some(claim.attempt_ref()),
                Act::Removed(_) => None,
            })
            .collect()
    }
}

proptest! {
    /// Whatever happens to a pool, and in whatever order, two attempts of one turn never run at once, and no attempt is started twice.
    ///
    /// Scenario: two cards each have an attempt offered to a pool; then up to 60 things happen in any order: a runner goes round, each of its first calls answered, made twice, lost, its answer lost, or left for the program to act on later, the last runner that registered or the one that it replaced; an attempt's turn is stopped; its claim lapses; what runs of it ends, well or lost in any way; a new runner registers in the place of the last; the program acts on a call that was left for later, whichever, though other calls came after it; or the launcher begins to fail, at reading, starting or removing, or to fail no more. The program offers a card's next attempt only once the one before is gone.
    ///
    /// Expected behavior:
    /// - no round starts an attempt while another of its card runs, even for a moment, and after each thing that happens, something runs of one attempt of each card at most, and so of one attempt of each turn;
    /// - after each, no attempt was started more than once.
    #[test]
    fn no_order_of_events_runs_two_attempts_of_one_turn_at_once_or_starts_one_twice(all in prop::collection::vec(happens(), 0..60)) {
        let mut model = Model::new();
        for happens in all {
            let said = format!("{happens:?}");
            model.play(happens);
            prop_assert!(model.beside.is_empty(), "{:?} was started beside another of its card by {said}", model.beside);
            for running in model.running() {
                prop_assert!(running.len() <= 1, "{running:?} run after {said}");
            }
            let mut started = model.started();
            started.sort_unstable();
            let times = started.len();
            started.dedup();
            prop_assert!(started.len() == times, "one of {started:?} was started twice by {said}");
        }
    }
}
