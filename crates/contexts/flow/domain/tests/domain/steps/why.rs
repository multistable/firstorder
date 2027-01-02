// SPDX-License-Identifier: Apache-2.0
//! Why a card waits: the state (of a card) that is told of it, with its sentence, whom it waits on, its station, what in the policy decides it and since when; and, in `attempt`, what is told beside it of the attempt of its turn.

mod agree;
mod asks;
mod attempt;
mod barred;
mod ended;
mod gone;
mod holds;
mod line_by_line;
mod paused;
mod since;
mod states;
mod told;
mod yes;

use firstorder_flow_domain::{
    Attempt, Decided, Detail, KeptAttempt, Known, Logged, PoolHeard, Situation, Slots, Told,
    Unlogged, Unsaid, Why, why,
};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{AskId, ConsultId, Role, Seq, Via};
use wire::flow::{Ending, Occasion, Since};
use wire::log::Event;

use crate::fixtures::{
    Log, actor, at, begun, claimed, created, ended, held, kept, person, sample, situation, started,
};

/// The moment at which the tests ask, in seconds after noon.
const NOW: u32 = 3_600;

/// The consult that a build of these tests asked, which the sample hand-over answers.
const CONSULT: ConsultId = ConsultId::numbered(70);

/// A card, as the store and the board tell it.
#[derive(Clone, Debug)]
struct Card {
    /// Its log.
    log: Log,
    /// Its situation.
    situation: Situation,
    /// What else of the board's reading is told of it.
    detail: Detail,
    /// What the store (of the flow) alone knows of it.
    unlogged: Unlogged,
}

impl Card {
    /// Returns a card in `role` with the log `log`, of an organisation with one pool, of one slot of each kind, whose runner (of a pool) called ten seconds ago, while an engine has the lease (of the engine).
    fn new(log: Log, role: Role) -> Self {
        Self {
            log,
            situation: situation(role),
            detail: Detail::default(),
            unlogged: Unlogged {
                pool: Some(PoolHeard {
                    slots: Slots {
                        build: 1,
                        investigate: 1,
                    },
                    heard: Some(at(NOW - 10)),
                }),
                leased_until: Some(at(NOW + 30)),
                ..Unlogged::default()
            },
        }
    }

    /// Returns it with no yes and no no.
    fn undecided(mut self) -> Self {
        self.situation.decided = Decided::Awaited;
        self
    }

    /// Returns it held by a person who took it.
    fn taken(mut self) -> Self {
        self.situation.holder = Open::Known(person());
        self
    }

    /// Returns it with the tag `paused` on it.
    fn paused(mut self) -> Self {
        self.situation = held(self.situation);
        self
    }

    /// Returns it in an organisation that was paused 50 seconds after noon, by the line (of the log) numbered 9.
    fn in_a_paused_organisation(mut self) -> Self {
        let since = line(50, 9);
        self.situation.organisation_paused = since.line;
        self.unlogged.paused_since = Some(since);
        self
    }

    /// Returns it with `attempt` as the one that the store keeps.
    fn keeping(mut self, attempt: KeptAttempt) -> Self {
        self.unlogged.kept = vec![attempt];
        self
    }

    /// Returns why it waits, an hour after noon.
    fn why(&self) -> Result<Why, Unsaid> {
        self.why_at(NOW)
    }

    /// Returns why it waits, `now` seconds after noon.
    fn why_at(&self, now: u32) -> Result<Why, Unsaid> {
        why(&self.known(&self.log.logged().unwrap(), now))
    }

    /// Returns what is told (of an attempt) of the turn that runs on it, an hour after noon.
    fn attempt(&self) -> Option<Told> {
        firstorder_flow_domain::told(&self.known(&self.log.logged().unwrap(), NOW))
    }

    /// Returns what is known of it `now` seconds after noon, where its log says `logged`.
    fn known<'a>(&'a self, logged: &'a Logged, now: u32) -> Known<'a> {
        Known {
            logged,
            situation: &self.situation,
            detail: &self.detail,
            unlogged: &self.unlogged,
            now: at(now),
        }
    }
}

/// Returns the log of a card that a person created 10 seconds after noon.
fn new() -> Log {
    Log::default().acted(actor(9), Via::Page, created(actor(9)), 10)
}

/// Returns the log of a card whose first turn, of `kind`, began 20 seconds after noon, on its second line (of the log).
fn going(kind: Kind) -> Log {
    new().by(Via::Engine, 20, started(1, 1, kind))
}

/// Returns the log of a card whose first turn, of `kind`, ended as `how` says 30 seconds after noon, on its third line (of the log).
fn over(kind: Kind, how: Ending) -> Log {
    going(kind).by(Via::Engine, 30, ended(1, 1, how))
}

/// Returns the log of a card whose first turn, a build, a pool claimed 40 seconds after noon, on its third line (of the log).
fn building() -> Log {
    going(Kind::Build).by(Via::Engine, 40, claimed(1, 1))
}

/// Returns the log of a card whose build ended as `how` says, and whose consult an investigation, its second turn, is to answer: that one began 40 seconds after noon, on its fourth line (of the log).
fn answering(how: Ending) -> Log {
    let consulted = begun(2, 2, Kind::Investigate, Occasion::Consulted);
    over(Kind::Build, how).by(Via::Engine, 40, consulted)
}

/// Returns a card in working whose build ended as `how` says, and whose answering turn handed its answer over 45 seconds after noon and ended five seconds later, on its seventh line (of the log): the answer is held, by the ask 28, of its comment's id.
fn answer_held(how: Ending) -> Card {
    let log = (answering(how).by(Via::Turn, 45, asked(28)))
        .by(Via::Turn, 45, sample("handover.given"))
        .by(Via::Engine, 50, ended(2, 1, Ending::Completed));
    let mut card = Card::new(log, Role::Working);
    card.situation.held_answers = vec![CONSULT];
    card
}

/// Returns the first attempt of the first turn, claimed and last heard of `s` seconds after noon.
fn heard(s: u32) -> KeptAttempt {
    KeptAttempt {
        heard: Some(at(s)),
        ..kept(1, 1, Attempt::Claimed)
    }
}

/// Returns the first attempt of the first turn, offered.
fn offered() -> KeptAttempt {
    kept(1, 1, Attempt::Offered)
}

/// Returns that something holds since the line (of the log) numbered `line`, written `s` seconds after noon.
fn line(s: u32, line: u64) -> Since {
    Since {
        at: at(s),
        line: Seq::new(line),
    }
}

/// Returns that something holds since `s` seconds after noon, which no line (of the log) says.
fn time(s: u32) -> Since {
    Since {
        at: at(s),
        line: None,
    }
}

/// Returns the log `log` with a person's `card.taken` 70 seconds after noon.
fn took(log: Log) -> Log {
    log.person(70, sample("card.taken"))
}

/// Returns the line (of the log) that adds the tag `id`: the first sample, of that tag.
fn tagged(id: &str) -> Event {
    of_the_tag("tag.added", id)
}

/// Returns the line (of the log) that takes the tag `id` off: the first sample, of that tag.
fn untagged(id: &str) -> Event {
    of_the_tag("tag.removed", id)
}

/// Returns the first sample line (of the log) of `kind`, a tag's, with the tag `id` in it.
fn of_the_tag(kind: &str, id: &str) -> Event {
    let mut line = serde_json::to_value(sample(kind)).unwrap();
    line["payload"]["tag"] = json!(id);
    serde_json::from_value(line).unwrap()
}

/// Returns the line (of the log) that puts the ask numbered `n`: the first sample, of that ask.
fn asked(n: u128) -> Event {
    let mut line = serde_json::to_value(sample("ask.put")).unwrap();
    line["payload"]["ask"] = json!(AskId::numbered(n));
    serde_json::from_value(line).unwrap()
}
