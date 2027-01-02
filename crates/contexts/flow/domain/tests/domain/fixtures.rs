// SPDX-License-Identifier: Apache-2.0
//! What the tests build their cases from: the numbers of turns, attempts and sessions, the events of a turn, a card's log written one line (of the log) at a time, the run that it folds into, and a card's situation.

use std::num::NonZeroU32;
use std::sync::LazyLock;

use firstorder_flow_domain::{
    Attempt, Decided, Gate, KeptAttempt, Logged, Run, Situation, Step, fold, judge,
};
use serde_json::json;
use wire::Sample;
use wire::access::Kind;
use wire::board::{
    ActorId, CardId, CardMoved, CardOwnerSet, CommentId, Grounds, Holder, LinkKind,
    PlatformCommand, PolicyNumber, Role, Seq, Spot, Via, Why,
};
use wire::flow::{
    AttemptClaimed, AttemptLost, AttemptNumber, AttemptRef, AttemptStarted, Ending, Loss, Occasion,
    RunnerId, SessionNumber, Spend, TurnEnded, TurnNumber, TurnStarted, TurnStopping, UsdMicros,
};
use wire::log::{Entry, Event};
use wire::object::Id;
use wire::{Open, Time};

/// The published language's sample events, which are made once: a test may write a line (of the log) some hundred thousand times.
static SAMPLES: LazyLock<Vec<Event>> = LazyLock::new(Event::samples);

/// Returns the turn numbered `n`.
pub(crate) fn turn(n: u32) -> TurnNumber {
    TurnNumber::new(NonZeroU32::new(n).unwrap())
}

/// Returns the attempt numbered `n`.
pub(crate) fn attempt(n: u32) -> AttemptNumber {
    AttemptNumber::new(NonZeroU32::new(n).unwrap())
}

/// Returns the attempt `a` of turn `n` as the store keeps it, where it is as `is` says, heard of and stopped at no time.
pub(crate) fn kept(n: u32, a: u32, is: Attempt) -> KeptAttempt {
    KeptAttempt {
        attempt: AttemptRef {
            card: CardId::numbered(1),
            turn: turn(n),
            attempt: attempt(a),
        },
        is,
        heard: None,
        stopped: None,
        spent: None,
    }
}

/// Returns the attempt `a` of turn `n` as the store keeps it once it reported that it had spent `usd_micros` millionths of a US dollar: started, and stopped at no time.
pub(crate) fn reported(n: u32, a: u32, usd_micros: u64) -> KeptAttempt {
    KeptAttempt {
        spent: Some(UsdMicros::new(usd_micros).unwrap()),
        ..kept(n, a, Attempt::Started)
    }
}

/// Returns `kept`, an attempt of a pool's, as a report leaves it that the organisation's pause answers to stop: leaving, stopped a minute after noon.
pub(crate) fn marked(kept: KeptAttempt) -> KeptAttempt {
    KeptAttempt {
        is: Attempt::Leaving,
        stopped: Some(at(60)),
        ..kept
    }
}

/// Returns the session numbered `n`.
pub(crate) fn session(n: u32) -> SessionNumber {
    SessionNumber::new(NonZeroU32::new(n).unwrap())
}

/// Returns the number `n` of a line (of the log).
pub(crate) fn seq(n: u64) -> Seq {
    Seq::new(n).unwrap()
}

/// Returns the start of turn `n` in session `s` of `kind`, the card's first turn of its kind.
pub(crate) fn started(n: u32, s: u32, kind: Kind) -> Event {
    begun(n, s, kind, Occasion::First)
}

/// Returns the start of turn `n` in session `s` of `kind`, for `occasion`, which says nothing of what the turn may read, since flow reads none of that.
pub(crate) fn begun(n: u32, s: u32, kind: Kind, occasion: Occasion) -> Event {
    Event::TurnStarted(TurnStarted {
        turn: turn(n),
        session: session(s),
        kind: Open::Known(kind),
        occasion: Open::Known(occasion),
        may_read: None,
    })
}

/// Returns the loss of attempt `a` of turn `n`, as `how` says, naming no spend.
pub(crate) fn lost(n: u32, a: u32, how: Loss) -> Event {
    Event::AttemptLost(AttemptLost {
        turn: turn(n),
        attempt: attempt(a),
        how: Open::Known(how),
        spend: None,
    })
}

/// Returns the loss of attempt `a` of turn `n`, as `how` says, which had spent `usd_micros` millionths of a US dollar.
pub(crate) fn lost_spending(n: u32, a: u32, how: Loss, usd_micros: u64) -> Event {
    Event::AttemptLost(AttemptLost {
        turn: turn(n),
        attempt: attempt(a),
        how: Open::Known(how),
        spend: Some(Spend {
            usd_micros: UsdMicros::new(usd_micros).unwrap(),
        }),
    })
}

/// Returns the claim of attempt `a` of turn `n` by the pool `default`, through its runner (of a pool) `runner-1`.
pub(crate) fn claimed(n: u32, a: u32) -> Event {
    Event::AttemptClaimed(AttemptClaimed {
        turn: turn(n),
        attempt: attempt(a),
        pool: Id::try_from("default".to_owned()).unwrap(),
        runner: "runner-1".parse::<RunnerId>().unwrap(),
    })
}

/// Returns that attempt `a` of turn `n` was heard to run.
pub(crate) fn heard(n: u32, a: u32) -> Event {
    Event::AttemptStarted(AttemptStarted {
        turn: turn(n),
        attempt: attempt(a),
    })
}

/// Returns the program's asking attempt `a` of turn `n` to stop.
pub(crate) fn stopping(n: u32, a: u32) -> Event {
    Event::TurnStopping(TurnStopping {
        turn: turn(n),
        attempt: attempt(a),
    })
}

/// Returns the end of turn `n` by its attempt `a`, as `how` says, at a cost of $2, naming no line (of the log) that its session read through.
pub(crate) fn ended(n: u32, a: u32, how: Ending) -> Event {
    Event::TurnEnded(TurnEnded {
        turn: turn(n),
        attempt: attempt(a),
        how: Open::Known(how),
        spend: Spend {
            usd_micros: UsdMicros::new(2_000_000).unwrap(),
        },
        read_through: None,
    })
}

/// Returns the end of turn `n` by its attempt `a` in a way that a newer program writes, `newer`, with a result that read through the line (of the log) numbered `read_through`, at no cost.
pub(crate) fn newer_end(n: u32, a: u32, read_through: u64) -> Event {
    Event::TurnEnded(TurnEnded {
        turn: turn(n),
        attempt: attempt(a),
        how: Open::Unknown(json!("newer")),
        spend: Spend {
            usd_micros: UsdMicros::new(0).unwrap(),
        },
        read_through: Some(seq(read_through)),
    })
}

/// Returns the entry that writes `event` about the card of the tests, numbered `n`, by the program itself, at noon, under the first policy.
pub(crate) fn entry(n: u64, event: Event) -> Entry {
    written(n, Open::Known(Via::Engine), 0, event)
}

/// Returns the entry that writes `event` about the card of the tests, numbered `n`, by actor 9, through `via`, `s` seconds after noon, under the first policy.
pub(crate) fn written(n: u64, via: Open<Via>, s: u32, event: Event) -> Entry {
    written_by(n, actor(9), via, s, event)
}

/// Returns the entry that writes `event` about the card of the tests, numbered `n`, by `actor`, through `via`, `s` seconds after noon, under the first policy.
fn written_by(n: u64, actor: ActorId, via: Open<Via>, s: u32, event: Event) -> Entry {
    let card: CardId = "00000000-0000-0000-0000-000000000100".parse().unwrap();
    Entry {
        seq: seq(n),
        spot: Some(Spot {
            card,
            revision: NonZeroU32::new(u32::try_from(n).unwrap()).unwrap(),
        }),
        at: at(s),
        actor,
        via,
        event,
        policy: PolicyNumber::new(NonZeroU32::MIN),
        cause: None,
    }
}

/// Returns the actor whose id is the number `n`.
pub(crate) fn actor(n: u32) -> ActorId {
    format!("00000000-0000-0000-0000-{n:012}").parse().unwrap()
}

/// Returns the line (of the log) that creates the card of the tests: the first sample's, which `reporter` reported and owns.
pub(crate) fn created(reporter: ActorId) -> Event {
    created_for(reporter, Some(reporter))
}

/// Returns the line (of the log) that creates the card of the tests: the first sample's, reported by `reporter`, which names `owner` as its owner, or no owner, as an earlier program wrote it.
pub(crate) fn created_for(reporter: ActorId, owner: Option<ActorId>) -> Event {
    let mut line = serde_json::to_value(sample("card.created")).unwrap();
    line["payload"]["reporter"] = json!(reporter);
    line["payload"]["owner"] = json!(owner);
    serde_json::from_value(line).unwrap()
}

/// Returns the line (of the log) that gives the card to `owner`.
pub(crate) const fn given_to(owner: ActorId) -> Event {
    Event::CardOwnerSet(CardOwnerSet { owner })
}

/// Returns a move of the card from `from` into dropped, on `grounds`.
pub(crate) fn dropped(from: Role, grounds: Grounds) -> Event {
    moved(from, Role::Dropped, grounds)
}

/// Returns a move of the card from `from` into `to`, on `grounds`.
pub(crate) fn moved(from: Role, to: Role, grounds: Grounds) -> Event {
    Event::CardMoved(CardMoved {
        from: Open::Known(from),
        to: Open::Known(to),
        grounds,
    })
}

/// Returns the platform's move of the card from `from` into `to`, for `why`.
pub(crate) fn platform(from: Role, to: Role, why: Why) -> Event {
    moved(from, to, Grounds::Platform(Open::Known(why)))
}

/// Returns the instant `s` seconds after noon of 20 December 2026, when the tests' lines (of the log) are written.
pub(crate) fn at(s: u32) -> Time {
    let noon: Time = serde_json::from_value(json!("2026-12-20T12:00:00Z")).unwrap();
    noon.plus_seconds(s)
}

/// Returns the first sample event of `kind`, as the published language gives it.
pub(crate) fn sample(kind: &str) -> Event {
    SAMPLES
        .iter()
        .find(|event| event.kind() == kind)
        .unwrap()
        .clone()
}

/// Returns the comment by which a person passes on the words of the comment 28, by which the sample hand-over answers its consult: the first sample comment, which names that one.
pub(crate) fn passed() -> Event {
    let mut line = serde_json::to_value(sample("comment.added")).unwrap();
    line["payload"]["passes"] = json!(CommentId::numbered(28));
    serde_json::from_value(line).unwrap()
}

/// Returns a line (of the log) that adds the link numbered `n`, of the kind `duplicate`, to another card: the first sample link, of that kind.
pub(crate) fn duplicate(n: u32) -> Event {
    let mut line = serde_json::to_value(sample("link.added")).unwrap();
    line["payload"]["link"] = json!(format!("00000000-0000-0000-0000-{n:012}"));
    line["payload"]["kind"] = json!(LinkKind::duplicate().as_str());
    serde_json::from_value(line).unwrap()
}

/// Returns a line (of the log) that removes the link numbered `n`: the first sample removal, of that link.
pub(crate) fn unlinked(n: u32) -> Event {
    let mut line = serde_json::to_value(sample("link.removed")).unwrap();
    line["payload"]["link"] = json!(format!("00000000-0000-0000-0000-{n:012}"));
    serde_json::from_value(line).unwrap()
}

/// Returns the pull line (of the log) of `kind`, `pull.opened`, `pull.merged` or `pull.closed`, of the pull that the link numbered `n` ties to the card: the first sample of that kind, of that link.
pub(crate) fn pull(kind: &str, n: u32) -> Event {
    let mut line = serde_json::to_value(sample(kind)).unwrap();
    line["payload"]["link"] = json!(format!("00000000-0000-0000-0000-{n:012}"));
    serde_json::from_value(line).unwrap()
}

/// A card's log, each of its lines (of the log) numbered after the one before it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Log(Vec<Entry>);

impl Log {
    /// Returns the log with `event` written after its last line (of the log) by the program, at noon.
    pub(crate) fn program(self, event: Event) -> Self {
        self.by(Via::Engine, 0, event)
    }

    /// Returns the log with `event` written after its last line (of the log) by a person on the page, `s` seconds after noon.
    pub(crate) fn person(self, s: u32, event: Event) -> Self {
        self.by(Via::Page, s, event)
    }

    /// Returns the log with `event` written after its last line (of the log) through `via`, `s` seconds after noon.
    pub(crate) fn by(self, via: Via, s: u32, event: Event) -> Self {
        self.acted(actor(9), via, event, s)
    }

    /// Returns the log with `event` written after its last line (of the log) by `actor`, through `via`, `s` seconds after noon.
    pub(crate) fn acted(mut self, actor: ActorId, via: Via, event: Event, s: u32) -> Self {
        let n = self.lines() + 1;
        self.0
            .push(written_by(n, actor, Open::Known(via), s, event));
        self
    }

    /// Returns how many lines (of the log) it holds, which is the number of the last.
    pub(crate) fn lines(&self) -> u64 {
        u64::try_from(self.0.len()).unwrap()
    }

    /// Returns the run that the log folds into.
    pub(crate) fn run(&self) -> Run {
        self.0.iter().fold(Run::default(), fold)
    }

    /// Returns what the log says of the card, its run with its marks, or none where it has no line (of the log).
    pub(crate) fn logged(&self) -> Option<Logged> {
        Logged::of(&self.0)
    }
}

/// Returns the platform's move into `to` for `why`, as the board offers it.
pub(crate) const fn into(to: Role, why: Why) -> PlatformCommand {
    PlatformCommand::Move { to, why }
}

/// Returns the situation of a card in `role`: the program holds it, it is closed where `role` is done or dropped, as the board closes a card, no sign-off of its is open, no hold stands and its organisation is not paused, it carries a yes, its type is gated, no consult stands, no answer is held, and the board offers no move of the platform's on it.
pub(crate) fn situation(role: Role) -> Situation {
    let closed = match &role {
        Role::Done | Role::Dropped => true,
        Role::Intake
        | Role::WaitingForYes
        | Role::WaitingToStart
        | Role::Working
        | Role::NeedsPerson
        | Role::AwaitingSignoff
        | Role::Landing => false,
    };
    Situation {
        role: Open::Known(role),
        holder: Open::Known(Holder::Program),
        closed,
        signoff_open: false,
        turns_held_by: Vec::new(),
        organisation_paused: None,
        decided: Decided::Yes,
        gate: Gate::Gated,
        consult: None,
        held_answers: Vec::new(),
        offered: Vec::new(),
    }
}

/// Returns the situation of a card in `role` that carries a no, as board gives a declined card: the program holds it, no hold stands, its type is gated, and the board offers no move of the platform's on it.
pub(crate) fn declined(role: Role) -> Situation {
    Situation {
        decided: Decided::No,
        ..situation(role)
    }
}

/// Returns `card`, its situation, with a hold of turns on it, by the tag `paused`.
pub(crate) fn held(card: Situation) -> Situation {
    Situation {
        turns_held_by: vec!["paused".parse().unwrap()],
        ..card
    }
}

/// Returns `card`, its situation, in an organisation that the line (of the log) numbered 40 paused.
pub(crate) fn paused(card: Situation) -> Situation {
    Situation {
        organisation_paused: Some(seq(40)),
        ..card
    }
}

/// Returns the step that the card of `run` and `situation` is judged to take at `now`, without its reason.
pub(crate) fn next_step(run: &Run, situation: &Situation, now: Time) -> Step {
    judge(run, situation, now).step
}

/// Returns a person, who holds a card that they took.
pub(crate) fn person() -> Holder {
    Holder::Person {
        actor: "00000000-0000-0000-0000-000000000005".parse().unwrap(),
    }
}

/// Returns the run that `events` fold into, from the run of a card on which nothing happened, each written as an entry numbered from 1 in its order.
pub(crate) fn folded(events: &[Event]) -> Run {
    events
        .iter()
        .zip(1..)
        .map(|(event, n)| entry(n, event.clone()))
        .fold(Run::default(), |run, entry| fold(run, &entry))
}
