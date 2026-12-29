// SPDX-License-Identifier: Apache-2.0
//! Law 44: what a pool's claims make of its attempts over any order of what happens to a pool of two slots and the turns of three cards.

use std::collections::{BTreeMap, BTreeSet};

use firstorder_flow_domain::{JudgedClaim, Listing, Pause, Slots, free_slots, judge_claim};
use proptest::prelude::*;
use wire::access::Kind;
use wire::board::CardId;
use wire::flow::AttemptRef;

use super::{Asked, claimed, named, paused};

/// How many builds the model's pool runs at once.
const BUILDS: u16 = 2;

/// Whether a runner (of a pool) could read what its pool holds.
#[derive(Clone, Copy, Debug)]
enum Pool {
    /// It read every attempt.
    Read,
    /// It could not.
    NotRead,
}

/// What becomes of the answer to a return.
#[derive(Clone, Copy, Debug)]
enum Answer {
    /// It reaches the runner (of a pool).
    Reaches,
    /// It is lost, once the program took the return.
    Lost,
}

/// One thing that happens in the program or in the pool of a model, some of it to a card, 1 to 3.
#[derive(Clone, Copy, Debug)]
enum Happens {
    /// The pool's runner calls `claim`.
    Claims(Pool),
    /// The answer to the pool's last call reaches it.
    Arrives,
    /// The program stops the card's turn.
    Stops(u8),
    /// The program finds the claim of the card's attempt lapsed.
    Lapses(u8),
    /// The pod of the card's attempt ends, or has ended, and its runner (of a pool) returns it.
    Returns(u8, Answer),
    /// The Job of the card's attempt goes, with no word.
    Vanishes(u8),
    /// The engine takes the first attempt that it was told is gone.
    Takes,
    /// The organisation is paused.
    Pauses,
    /// It is resumed.
    Resumes,
}

/// Returns any one thing that happens.
fn happens() -> impl Strategy<Value = Happens> {
    let answer = prop_oneof![Just(Answer::Reaches), Just(Answer::Lost)];
    prop_oneof![
        4 => Just(Happens::Claims(Pool::Read)),
        1 => Just(Happens::Claims(Pool::NotRead)),
        4 => Just(Happens::Arrives),
        1 => (1..=3_u8).prop_map(Happens::Stops),
        1 => (1..=3_u8).prop_map(Happens::Lapses),
        2 => (1..=3_u8, answer).prop_map(|(card, answer)| Happens::Returns(card, answer)),
        1 => (1..=3_u8).prop_map(Happens::Vanishes),
        3 => Just(Happens::Takes),
        1 => Just(Happens::Pauses),
        2 => Just(Happens::Resumes),
    ]
}

/// The attempt of a card that the program keeps.
#[derive(Clone, Debug)]
struct Row {
    /// Its card, its turn and its number.
    names: (u8, u32, u32),
    /// Whether, and how, it is claimed: none while it is offered.
    claim: Option<(Asked, Listing)>,
}

impl Row {
    /// Returns the attempt.
    fn attempt(&self) -> AttemptRef {
        let (card, n, a) = self.names;
        named(card, n, a)
    }
}

/// Whether the pod of an attempt's Job lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pod {
    /// It does.
    Lives,
    /// It ended.
    Ended,
}

/// What the engine offers once an attempt is gone.
#[derive(Clone, Copy, Debug)]
enum Next {
    /// The next attempt of its turn.
    Attempt,
    /// The first of its card's next turn, since its turn ended with it.
    Turn,
}

/// A model of one pool of [`BUILDS`] slots and the turns of three cards: the program's side, whose claims are judged by the flow's rules, and the pool's, which keeps its protocol: each answer reaches it before its next call or never, it removes what an answer says before it starts a claim, and it removes a Job whose pod ended once its return was answered.
struct Model {
    /// The attempt of each card, in the order in which each was offered.
    rows: Vec<Row>,
    /// The attempts that the program was told are gone, each once, with what comes after it, until the engine takes it.
    told: Vec<(AttemptRef, Next)>,
    /// The pause, where one stands.
    pause: Option<Pause>,
    /// The attempts that a call listed or returned.
    reached: BTreeSet<AttemptRef>,
    /// The Jobs that stand in the pool, by their attempt.
    jobs: BTreeMap<AttemptRef, Pod>,
    /// The answer to the pool's last call, until it reaches the pool.
    answer: Option<JudgedClaim>,
}

impl Model {
    /// Returns a model of three cards whose first turns have each just begun, so that more is offered than the pool has slots.
    fn new() -> Self {
        let first = |card| Row {
            names: (card, 1, 1),
            claim: None,
        };
        Self {
            rows: vec![first(1), first(2), first(3)],
            told: Vec::new(),
            pause: None,
            reached: BTreeSet::new(),
            jobs: BTreeMap::new(),
            answer: None,
        }
    }

    /// Plays `happens`, on the program's side and the pool's.
    fn play(&mut self, happens: Happens) {
        match happens {
            Happens::Claims(pool) => self.claim(pool),
            Happens::Arrives => {
                let Some(answer) = self.answer.take() else {
                    return;
                };
                for attempt in answer.stopped.iter().chain(&answer.lapsed) {
                    self.jobs.remove(attempt);
                }
                for attempt in answer.claimed.into_iter().chain(answer.again) {
                    self.jobs.insert(attempt, Pod::Lives);
                }
            }
            Happens::Stops(card) => self.ask(card, Asked::Stopped),
            Happens::Lapses(card) => self.ask(card, Asked::Lapsed),
            Happens::Returns(card, answer) => self.hand_back(card, answer),
            Happens::Vanishes(card) => {
                let id = CardId::numbered(card.into());
                self.jobs.retain(|attempt, _| attempt.card != id);
            }
            Happens::Takes => {
                if !self.told.is_empty() {
                    let (attempt, next) = self.told.remove(0);
                    self.go(attempt, next);
                }
            }
            Happens::Pauses => self.pause = Some(paused()),
            Happens::Resumes => self.pause = None,
        }
    }

    /// Asks the claimed attempt of `card` to go, as `asked` says; one that is offered is withdrawn (of an offer) where its turn is stopped, and the card's next turn begins.
    fn ask(&mut self, card: u8, asked: Asked) {
        let row = self.rows.iter_mut().find(|row| row.names.0 == card);
        let row = row.expect("a row a card");
        match (&mut row.claim, asked) {
            (Some((stands, _)), Asked::Stopped) => *stands = Asked::Stopped,
            (Some((stands @ Asked::No, _)), Asked::Lapsed) => *stands = Asked::Lapsed,
            (None, Asked::Stopped) => {
                let attempt = row.attempt();
                self.go(attempt, Next::Turn);
            }
            (_, Asked::No | Asked::Lapsed) => {}
        }
    }

    /// Drops the row of `attempt`, where it stands, and offers `next`.
    fn go(&mut self, attempt: AttemptRef, next: Next) {
        let Some(place) = self.rows.iter().position(|row| row.attempt() == attempt) else {
            return;
        };
        let (card, n, a) = self.rows.remove(place).names;
        self.rows.push(Row {
            names: match next {
                Next::Attempt => (card, n, a + 1),
                Next::Turn => (card, n + 1, 1),
            },
            claim: None,
        });
    }

    /// Tells the program that `attempt` is gone, once, and that `next` comes after it.
    fn tell(&mut self, attempt: AttemptRef, next: Next) {
        if self.told.iter().all(|(told, _)| *told != attempt) {
            self.told.push((attempt, next));
        }
    }

    /// Plays the end of the pod of `card`'s Job, where one stands, and its return: a claimed attempt is listed by it, and gone.
    fn hand_back(&mut self, card: u8, answer: Answer) {
        let id = CardId::numbered(card.into());
        let Some(attempt) = self.jobs.keys().copied().find(|one| one.card == id) else {
            return;
        };
        self.answer = None;
        self.jobs.insert(attempt, Pod::Ended);
        self.reached.insert(attempt);
        let row = self.rows.iter_mut().find(|row| row.attempt() == attempt);
        if let Some((asked, listing)) = row.and_then(|row| row.claim.as_mut()) {
            *listing = Listing::Listed;
            let next = match asked {
                Asked::No | Asked::Lapsed => Next::Attempt,
                Asked::Stopped => Next::Turn,
            };
            self.tell(attempt, next);
        }
        match answer {
            Answer::Reaches => {
                self.jobs.remove(&attempt);
            }
            Answer::Lost => {}
        }
    }

    /// Plays one `claim`, whose runner (of a pool) could read its pool as `pool` says, and checks what it is answered.
    fn claim(&mut self, pool: Pool) {
        self.answer = None;
        let names: Option<Vec<_>> = match pool {
            Pool::Read => Some(self.jobs.keys().copied().collect()),
            Pool::NotRead => None,
        };
        let held: Vec<_> = self
            .rows
            .iter()
            .filter_map(|row| {
                let (asked, listing) = row.claim?;
                Some(claimed(row.attempt(), Kind::Build.into(), asked, listing))
            })
            .collect();
        let slots = Slots {
            build: BUILDS,
            investigate: 0,
        };
        let free = free_slots(slots, &held, names.as_deref());
        let offers = self.rows.iter().filter(|row| row.claim.is_none());
        let offers = offers.map(Row::attempt).take(free.build.into()).collect();
        let judged = judge_claim(&held, offers, names.as_deref(), self.pause.as_ref());

        for attempt in &judged.again {
            let reached = self.reached.contains(attempt);
            assert!(
                !reached,
                "{attempt:?} reached its pool, and is handed again"
            );
        }
        if names.is_none() || self.pause.is_some() {
            assert_eq!((&judged.claimed, &judged.again), (&vec![], &vec![]));
        }
        if names.is_none() {
            assert_eq!((&judged.listed, &judged.gone), (&vec![], &vec![]));
        }
        self.reached.extend(names.into_iter().flatten());
        for row in &mut self.rows {
            let attempt = row.attempt();
            if judged.claimed.contains(&attempt) {
                row.claim = Some((Asked::No, Listing::Unlisted));
            }
            if let Some((_, listing)) = &mut row.claim
                && judged.listed.contains(&attempt)
            {
                *listing = Listing::Listed;
            }
        }
        for gone in &judged.gone {
            let next = match gone.how {
                Some(_) => Next::Attempt,
                None => Next::Turn,
            };
            self.tell(gone.attempt, next);
        }
        self.answer = Some(judged);
    }
}

proptest! {
    /// Whatever the order of claims, lists, answers lost, stops, lapses, returns and pauses, no two attempts of one card run at once, a pool claims no more than it has slots, and no attempt that reached its pool is handed out again.
    ///
    /// Scenario: the first attempts of the turns of three cards, whose numbers are the same, are offered to a pool of 2 slots; then up to 80 things happen in any order: the pool's runner claims, and names every Job that stands, or cannot read them; the answer to its last call reaches the pool, before its next call, or never; a turn is stopped; a claim lapses; a Job's pod ends and is returned, and the return's answer reaches the runner or is lost; a Job goes with no word; the engine takes an attempt that it was told is gone, and offers the next of its turn, or of the card's next turn where its turn was stopped; and the organisation is paused and resumed.
    ///
    /// Expected behavior:
    /// - after each thing that happens, at most one pod of each card lives, and at most 2 attempts are claimed;
    /// - no attempt that a call listed, or that was returned, is handed out again;
    /// - nothing is handed out while a pause stands or to a call that could not read its pool, which lists nothing and shows nothing gone.
    #[test]
    fn a_pools_claims_never_pass_its_slots_or_run_two_attempts_of_a_card(all in prop::collection::vec(happens(), 0..80)) {
        let mut model = Model::new();
        for happens in all {
            model.play(happens);
            for card in 1..=3 {
                let id = CardId::numbered(card);
                let lives = model.jobs.iter().filter(|(attempt, pod)| attempt.card == id && **pod == Pod::Lives);
                prop_assert!(lives.count() <= 1, "pods of {:?} live after {happens:?}", model.jobs);
            }
            let held = model.rows.iter().filter(|row| row.claim.is_some()).count();
            prop_assert!(held <= BUILDS.into(), "{held} are claimed after {happens:?}");
        }
    }
}
