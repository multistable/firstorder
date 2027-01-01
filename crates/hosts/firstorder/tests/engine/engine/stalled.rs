// SPDX-License-Identifier: Apache-2.0
//! The engine killed and frozen in process: stores that pass every call to the real ones, and make the engine wait at one that the test names, in its beat or in a call that the beat handed out, so that a beat dropped there, with its calls, is an engine killed there, and one let go later is an engine that froze there. The stores are in `stores`, the clauses of the engine killed in `killed`, and those of the engine frozen in `frozen`; each asserts on what the database kept, and none on what a beat answered. The clauses of an effect (an act owed outside), in the tests of the effects, and the tests of a consent kill and freeze an engine by the same stores, over an outside of their own.
//!
//! An instant is one between two calls. The engine writes nothing of its own between them, so for the database the instant after a call is the one before the next. An engine that dies while a statement runs is not made here.

mod frozen;
mod killed;
mod stores;

use std::future::Future;
use std::num::NonZeroU16;
use std::ops::Range;

use board_application::{Read, read_card};
use board_infrastructure::PostgresCell as BoardCell;
use board_ports::Store as _;
use flow_application::{
    Cell as _, CellParts, EffectKey, Engine, Failure, InOrganisation as _, KeptEffect, LeaseNumber,
    Performed,
};
use flow_infrastructure::PostgresCell as FlowCell;
use flow_processes::{Calls, Rotation, beat};
use landing_application::testing::Scripted;
use wire::Open;
use wire::board::{CardId, Role};

pub(super) use self::stores::Stop;
use self::stores::{Stall, Stalled};
use super::advance::accepted;
use super::organisations::{Outside, Within};
use super::{Both, MANY, back};

/// A time, in seconds after the tests' epoch, that is after every time of a test: a card due at any time is due by it.
const EVER: u32 = 1_000_000;

/// A part of the beat that moves an accepted card: the four together hold each of the beat's calls once, so that a clause of every call is as many tests as it has parts, each inside its time.
#[derive(Clone, Copy, Debug)]
enum Part {
    /// From the beat's first call until the end of its look for the offers (of an attempt) that no engine signed: the lease held, the places read, and the organisation, which has no such offer, looked in.
    Look,
    /// From there until the follow is kept: the organisations with work read, their parts given and the log followed.
    Follow,
    /// From there until the last unit before the advance is kept: the cards due read, and the policy in force.
    Due,
    /// The rest: the card advanced, and the effects due read, of which it owes none.
    Advance,
}

/// The names of the calls that an engine makes of its stores, in order, in the beat that follows an accepted card's two lines and moves the card. A call is numbered from 1.
struct Moving(Vec<&'static str>);

impl Moving {
    /// Returns the name of the call `number`.
    fn name(&self, number: usize) -> &'static str {
        self.0[number - 1]
    }

    /// Returns the numbers of the calls that end four units: the look's, the follow's, the last before the advance, and the advance's. The one unit after it reads the time by which effects are due.
    fn kept_units(&self) -> [usize; 4] {
        let finishes = self
            .0
            .iter()
            .zip(1..)
            .filter(|(call, _)| **call == "finish");
        let ends: Vec<usize> = finishes.map(|(_, number)| number).collect();
        let [looked, followed, .., read, moved, _] = ends[..] else {
            panic!("the beat keeps fewer units than five: {:?}", self.0)
        };
        assert_eq!(self.name(looked - 1), "unsigned", "{:?}", self.0);
        assert_eq!(self.name(moved - 1), "keep_due", "{:?}", self.0);
        [looked, followed, read, moved]
    }

    /// Returns the numbers of the calls of `part`.
    fn part(&self, part: Part) -> Range<usize> {
        let [looked, followed, read, _] = self.kept_units();
        match part {
            Part::Look => 1..looked + 1,
            Part::Follow => looked + 1..followed + 1,
            Part::Due => followed + 1..read + 1,
            Part::Advance => read + 1..self.0.len() + 1,
        }
    }

    /// Returns what is kept once the store has acted in the call `number`, and before the next: only the end of a unit keeps anything.
    fn kept_at(&self, number: usize) -> Kept {
        let [_, followed, _, moved] = self.kept_units();
        if number < followed {
            UNFOLLOWED
        } else if number < moved {
            FOLLOWED
        } else {
            MOVED
        }
    }

    /// Returns what is kept once another engine has beaten after one that kept what it did up to the call `number`: the card moved, by the one engine or by the other, which then follows the move's line.
    fn kept_after_the_next(&self, number: usize) -> Kept {
        let [.., moved] = self.kept_units();
        if number < moved { MOVED } else { FINISHED }
    }
}

/// What the database keeps of one card and of the engine's place, which a test compares: read outside any unit and with no lock, so that it is read beside a frozen engine that holds the card's row.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Kept {
    /// The card's role.
    role: Open<Role>,
    /// How many lines the card has.
    lines: u32,
    /// Whether the card is due at some time.
    due: bool,
    /// How many lines of the organisation's log stand past the engine's place.
    unfollowed: usize,
}

/// What is kept of an accepted card that no engine followed: its two lines, past the place.
const UNFOLLOWED: Kept = Kept {
    role: Open::Known(Role::Intake),
    lines: 2,
    due: false,
    unfollowed: 2,
};

/// What is kept of an accepted card whose lines were followed: it is due.
const FOLLOWED: Kept = Kept {
    role: Open::Known(Role::Intake),
    lines: 2,
    due: true,
    unfollowed: 0,
};

/// What is kept of an accepted card once it has moved: the move's line, which none followed, and no due time.
const MOVED: Kept = Kept {
    role: Open::Known(Role::WaitingToStart),
    lines: 3,
    due: false,
    unfollowed: 1,
};

/// What is kept of an accepted card that the engine finished: it moved once, the move's line was followed, and nothing more is due, since its build has no pool to be offered to.
const FINISHED: Kept = Kept {
    role: Open::Known(Role::WaitingToStart),
    lines: 3,
    due: false,
    unfollowed: 0,
};

/// Has `engine`, whose lease is numbered `mine` or that has none, beat once, beside `calls`, and waits for the calls in flight then, those that the beat handed out among them: what the engine does of its own is done once this ends. What the beat answers is not asked, but that it did not fail.
async fn beats_through<E: Engine<Within: 'static>>(
    engine: &E,
    mine: &mut Option<LeaseNumber>,
    calls: &mut Calls,
    rotation: &mut Rotation,
) -> Result<(), Failure> {
    let beaten = beat(engine, mine, calls, rotation).await;
    back(calls).await;
    beaten.map(drop)
}

impl Both {
    /// Creates a card in intake at `seconds`, which a person accepts a second later, and returns it.
    async fn yes(&mut self, seconds: u32) -> CardId {
        let [made] = self.created(seconds, 1).await[..] else {
            panic!("one card")
        };
        self.written(seconds + 1, &[accepted(made)]).await;
        made
    }

    /// Returns what the database keeps of `card` and of the engine's place.
    async fn kept(&self, card: CardId) -> Kept {
        let (board, cell) = (self.board(0), self.cell(0));
        let unfollowed = async {
            let places = cell.places().await.unwrap();
            let place = places
                .into_iter()
                .find(|(organisation, _)| *organisation == self.organisation)
                .and_then(|(_, place)| place.followed);
            let limit = NonZeroU16::new(MANY).unwrap();
            board.follow(place, limit).await.unwrap().lines.len()
        };
        let (read, due, unfollowed) = tokio::join!(
            Box::pin(read_card(&board, card)),
            Box::pin(self.due(EVER)),
            Box::pin(unfollowed),
        );
        let read = match read.unwrap() {
            Some(Read::Card(read)) => read,
            Some(Read::Newer { board: _, kind, v }) => {
                panic!("the card holds a newer line: {kind} {v}")
            }
            None => panic!("the board does not hold the card"),
        };
        Kept {
            role: read.role,
            lines: read.revision.get(),
            due: due.contains(&card),
            unfollowed,
        }
    }

    /// Settles every card made so far, by hand: the engine's place is at the log's head, and no card is due, so that the next beat does nothing for any of them. A clause that goes through a beat's calls, with a card of its own for each, has so each card alone in the beat that it is made for.
    async fn settled(&self) {
        self.empty
            .kept(
                "UPDATE places SET followed = head.seq FROM head WHERE head.org = places.org;
                UPDATE runs SET due_at = NULL",
            )
            .await
            .unwrap();
    }

    /// Returns the engine whose units are each at `seconds`, each of whose stores' calls passes through `stall`, over a forge that answers nothing.
    fn stalled(
        &self,
        seconds: u32,
        stall: &Stall,
    ) -> CellParts<BoardCell, Stalled<FlowCell>, Stalled<Within<'_>>> {
        self.stalled_over(seconds, stall, Outside::default())
    }

    /// Returns the engine that [`Both::stalled`] does, over `outside`.
    fn stalled_over(
        &self,
        seconds: u32,
        stall: &Stall,
        outside: impl Into<Outside>,
    ) -> CellParts<BoardCell, Stalled<FlowCell>, Stalled<Within<'_>>> {
        let parts = self.engine(seconds, outside);
        CellParts {
            board: parts.board,
            flow: stall.over(parts.flow),
            organisations: stall.over(parts.organisations),
        }
    }

    /// Has one engine, whose lease is numbered `mine` or that has none, beat at each of `beats`, in seconds, to the end of each and of the calls that it handed out, and returns the calls that the last made of its stores. What a beat answers is not asked: the test reads what was kept.
    async fn works(&self, mine: Option<LeaseNumber>, beats: &[u32]) -> Vec<&'static str> {
        self.works_over(mine, beats, Outside::default()).await
    }

    /// Has one engine beat as [`Both::works`] does, over `outside`, and returns the calls that its last beat made of its stores, with those of what it handed out.
    pub(super) async fn works_over(
        &self,
        mut mine: Option<LeaseNumber>,
        beats: &[u32],
        outside: impl Into<Outside>,
    ) -> Vec<&'static str> {
        let outside = outside.into();
        let (handed, rotation) = (&mut Calls::default(), &mut Rotation::default());
        let mut calls = Vec::new();
        for &seconds in beats {
            let stall = Stall::at(Stop::Nowhere);
            let engine = self.stalled_over(seconds, &stall, &outside);
            let beating = Box::pin(beats_through(&engine, &mut mine, handed, rotation));
            beating.await.unwrap();
            calls = stall.calls();
        }
        calls
    }

    /// Has one engine whose units are at `seconds` perform `effect`, over `forge`, and returns what became of it, and how many times it read the log of a card that it had locked: once for each look at the card, where no failure of the effect is to be told.
    pub(super) async fn performs_counted(
        &self,
        seconds: u32,
        effect: KeptEffect,
        forge: &Scripted,
    ) -> (Result<Performed, Failure>, usize) {
        let stall = Stall::at(Stop::Nowhere);
        let engine = self.stalled_over(seconds, &stall, forge);
        let within = engine.in_organisation(&self.organisation).await.unwrap();
        let performed = within.perform(effect.id, &mut None).await;
        let calls = stall.calls();
        let looks = calls.iter().filter(|call| **call == "lines").count();
        (performed, looks)
    }

    /// Returns the calls of the beat that moves an accepted card, as an engine makes them at 110 s for a card made for it, which is then settled. A beat at 10 s, for another card, comes before it: it gives the organisation the engine's place, without which no engine looks there. Every such beat of a test after it makes the same calls, except that an engine with a lease renews it where this one claims one.
    async fn moving(&mut self) -> Moving {
        let mut calls = Vec::new();
        for start in [0, 100] {
            let card = self.yes(start).await;
            calls = self.works(None, &[start + 10]).await;
            assert_eq!(self.kept(card).await, MOVED, "{calls:?}");
            self.settled().await;
        }
        Moving(calls)
    }

    /// Has an engine with no lease beat at `seconds`, and kills it at `stop`: its beat is dropped there, or the call that it handed out, with every unit that it holds. Waits until `card`, the one that it works on, is free of its lock, and returns the last call that it made of its stores, or none where it was done before the stop.
    async fn killed(&self, seconds: u32, card: CardId, stop: Stop) -> Option<&'static str> {
        let owes = EffectKey::ReadPulls(card);
        self.killed_over(seconds, owes, stop, Outside::default())
            .await
    }

    /// Has an engine beat and kills it as [`Both::killed`] does, over `outside`, waits until whoever owes the effect known by `key` is free of its lock, and returns the last call that it made of its stores, or none where it was done before the stop.
    pub(super) async fn killed_over(
        &self,
        seconds: u32,
        key: EffectKey,
        stop: Stop,
        outside: impl Into<Outside>,
    ) -> Option<&'static str> {
        let stall = Stall::at(stop);
        let engine = self.stalled_over(seconds, &stall, outside);
        // The calls are the beat's own here, so that they die with it.
        let living = async {
            let (mut calls, mut rotation) = (Calls::default(), Rotation::default());
            Box::pin(beats_through(&engine, &mut None, &mut calls, &mut rotation)).await
        };
        let last = tokio::select! {
            biased;
            () = stall.reached() => stall.calls().pop(),
            _ = living => None,
        };
        // Either lock waits for the dead engine's rollback. Its unit is finished, and not dropped, since a dropped one is rolled back later, by a task of the driver's.
        match key {
            EffectKey::ReadPulls(card) => {
                let free = self.locked(seconds, &[card]).await;
                self.board(seconds).finish(free).await.unwrap();
            }
            EffectKey::BindInstallation(consent) => {
                self.consent(consent).await;
            }
        }
        last
    }

    /// Has an engine, whose lease is numbered `mine` or that has none, beat at `seconds`, freezes it at `stop`, lets it go once `meanwhile` has ended, waits for the end of its beat and of the calls that it handed out, and returns what `meanwhile` answered. What the beat answers is not asked: the test reads what was kept.
    async fn frozen<T>(
        &self,
        seconds: u32,
        mine: Option<LeaseNumber>,
        stop: Stop,
        meanwhile: impl Future<Output = T>,
    ) -> T {
        self.frozen_over(seconds, mine, stop, Outside::default(), meanwhile)
            .await
    }

    /// Has an engine beat, freezes it and lets it go as [`Both::frozen`] does, over `outside`, and returns what `meanwhile` answered.
    pub(super) async fn frozen_over<T>(
        &self,
        seconds: u32,
        mut mine: Option<LeaseNumber>,
        stop: Stop,
        outside: impl Into<Outside>,
        meanwhile: impl Future<Output = T>,
    ) -> T {
        let stall = Stall::at(stop);
        let engine = self.stalled_over(seconds, &stall, outside);
        let (calls, rotation) = (&mut Calls::default(), &mut Rotation::default());
        let mut beating = Box::pin(beats_through(&engine, &mut mine, calls, rotation));
        tokio::select! {
            biased;
            () = stall.reached() => {}
            _ = &mut beating => panic!("the beat ended before {stop:?}: {:?}", stall.calls()),
        }
        let answer = meanwhile.await;
        stall.let_go();
        let _ = beating.await;
        answer
    }
}
