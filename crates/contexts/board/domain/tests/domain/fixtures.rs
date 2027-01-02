// SPDX-License-Identifier: Apache-2.0
//! What the tests build their cases from: ids by number, a time, a board whose bugs wait for a yes and whose questions do not, callers of each sort, and a card made by its own commands.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::str::FromStr;

use firstorder_board_domain::{
    Attempt, Card, Channel, Decision, Declared, Engineer, Given, MayRead, Presence, Stop, Stored,
    Written, decide, decide_platform, evolve,
};
use serde_json::json;
use wire::access::{Caller, Classification, Kind, Role as PersonRole, Surface, Turn};
use wire::board::{
    Accept, ActorId, Addressee, Bytes, CardId, Command, Comment, Consult, Create, Move, Pause,
    PlatformCommand, PolicyNumber, Reopen, Seq, Why,
};
use wire::log::{Entry, Event};
use wire::policy::{Hold, Stops};
use wire::{Code, Open, Refusal, Time};

/// Returns the id of sort `T` whose UUID is the number `n`.
pub(crate) fn id<T: FromStr>(n: u128) -> T
where
    T::Err: std::fmt::Debug,
{
    format!("00000000-0000-0000-0000-{n:012x}").parse().unwrap()
}

/// Returns the instant `text`, written as RFC 3339 writes it.
pub(crate) fn at(text: &str) -> Time {
    serde_json::from_value(json!(text)).unwrap()
}

/// The time at which the tests decide: noon of 19 December 2026.
pub(crate) fn now() -> Time {
    at("2026-12-19T12:00:00Z")
}

/// The engineer who is present.
pub(crate) fn ada() -> ActorId {
    id(1)
}

/// The engineer who is absent.
pub(crate) fn grace() -> ActorId {
    id(2)
}

/// The reporter.
pub(crate) fn reporter() -> ActorId {
    id(3)
}

/// What the turns of a team may read whose policy lets an investigation read internal data alone, as a build does: none of its words is held. The facts that [`given`] gives say so.
pub(crate) const INTERNAL_ALONE: MayRead = MayRead {
    build: Classification::Internal,
    investigate: Classification::Internal,
};

/// The owner of the board's channel `direct`, who is no engineer.
pub(crate) fn steward() -> ActorId {
    id(40)
}

/// The card of the tests.
pub(crate) fn card_id() -> CardId {
    id(100)
}

/// Returns the given facts: a board whose bugs wait for a yes and whose questions do not, with a reopen window of 14 days; its channel `direct`, the steward's, whose rule gives a card to its reporter; both engineers, the reporter and the steward as those who may own a card; two engineers, the first present; every turn one that reads internal data alone; the number 7.
pub(crate) fn given() -> Given {
    let board = serde_json::from_value(json!({
        "id": "fo",
        "prefix": "FO",
        "columns": [{"name": "Inbox", "role": "intake"}],
        "types": {"bug": {"gated": true}, "question": {"gated": false}},
        "reopen_within_days": 14
    }))
    .unwrap();
    Given {
        board,
        channels: vec![Channel::direct(Some(steward()))],
        may_own: BTreeSet::from([ada(), grace(), reporter(), steward()]),
        tags: BTreeMap::new(),
        from_reporter: None,
        turns_card: None,
        number: NonZeroU32::new(7).unwrap(),
        today: BTreeMap::new(),
        engineers: vec![
            Engineer {
                actor: ada(),
                presence: Presence::Present,
            },
            Engineer {
                actor: grace(),
                presence: Presence::Absent,
            },
        ],
        may_read: INTERNAL_ALONE,
        file: None,
    }
}

/// Returns a person of `role` at the page.
pub(crate) fn person(actor: ActorId, role: PersonRole) -> Caller {
    Caller::Person {
        actor,
        role,
        surface: Surface::Page,
    }
}

/// Returns the engineer at the page.
pub(crate) fn engineer() -> Caller {
    person(ada(), PersonRole::Engineer)
}

/// Returns a turn of `kind` on the card of the tests, in `attempt`.
pub(crate) fn turn(kind: Kind, attempt: Attempt) -> Caller {
    Caller::Turn(Turn {
        actor: id(50),
        kind,
        card: card_id(),
        number: wire::flow::TurnNumber::FIRST,
        live: attempt == Attempt::Live,
    })
}

/// Returns the entry that writes `event` about the card, by `caller` at `time`, numbered `seq`, under the first policy: built as it is decided, and never through JSON, so that a test that writes it to the store and reads it back sees what the store loses.
pub(crate) fn entry(seq: u64, caller: &Caller, time: Time, event: &Event) -> Entry {
    Entry {
        seq: Seq::new(seq).unwrap(),
        spot: None,
        at: time,
        actor: *caller.actor(),
        via: Open::Known(caller.via()),
        event: event.clone(),
        policy: PolicyNumber::new(NonZeroU32::MIN),
        cause: None,
    }
}

/// Returns the stop of a card's work that a line of `caller`'s makes at `time`, for `reason`, where it gives one.
pub(crate) fn stop(caller: &Caller, time: Time, reason: Option<&str>) -> Stop {
    Stop {
        by: *caller.actor(),
        via: Open::Known(caller.via()),
        at: time,
        reason: reason.map(str::to_owned),
    }
}

/// Decides `command` by `caller` on `card` at `time`, and folds what it writes about the card, numbering the entries on from `seq`.
pub(crate) fn apply(
    card: Option<Card>,
    command: &Command,
    caller: &Caller,
    time: Time,
    seq: &mut u64,
) -> (Option<Card>, Vec<Entry>) {
    let written = decide(card.as_ref(), command, caller, &given(), time).unwrap();
    let id = card.as_ref().map_or(card_id(), |card| card.id);
    let mut card = card;
    let mut entries = Vec::new();
    for line in written.into_iter().filter(|line| line.card == id) {
        *seq += 1;
        let line = entry(*seq, caller, time, &line.event);
        card = evolve(card, &line);
        entries.push(line);
    }
    (card, entries)
}

/// Returns the card of the tests as the reporter created it, a bug in intake, and the entries that made it.
pub(crate) fn bug() -> (Card, Vec<Entry>) {
    let mut seq = 0;
    let (card, entries) = apply(
        None,
        &create_bug(),
        &person(reporter(), PersonRole::Reporter),
        now(),
        &mut seq,
    );
    (card.unwrap(), entries)
}

/// Returns three copies of the bug that stand short of the gate, each made by its own commands: accepted by ada in intake; accepted, then moved by ada into waiting for a yes; and withdrawn by its reporter into dropped, then reopened by ada into intake, with nothing decided.
pub(crate) fn short_of_the_gate() -> [Card; 3] {
    let mut seq = 10;
    let accept = Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
    });
    let to = |role| Command::Move(Move { to: role });
    let reopen = Command::Reopen(Reopen {
        reason: "It came back.".to_owned(),
    });
    let mut step = |card, command: &Command, caller| {
        apply(Some(card), command, &caller, now(), &mut seq)
            .0
            .unwrap()
    };
    let accepted = step(bug().0, &accept, engineer());
    let moved = step(
        accepted.clone(),
        &to(wire::board::Role::WaitingForYes),
        engineer(),
    );
    let withdrawn = step(
        bug().0,
        &to(wire::board::Role::Dropped),
        person(reporter(), PersonRole::Reporter),
    );
    let reopened = step(withdrawn, &reopen, engineer());
    [accepted, moved, reopened]
}

/// Returns what the reporter's create of the card of the tests says: a bug, and nothing more that a create may leave out. It is the one whole create of the tests, which every other changes by its fields.
pub(crate) fn a_bug() -> Create {
    Create {
        id: card_id(),
        title: "The export drops the last line".to_owned(),
        body: None,
        r#type: Some("bug".parse().unwrap()),
        priority: None,
        tags: Vec::new(),
        board: None,
        from: None,
        take: None,
        channel: None,
    }
}

/// Returns the reporter's create of the card of the tests: a bug with no tags.
pub(crate) fn create_bug() -> Command {
    Command::Create(a_bug())
}

/// Returns the file numbered 500, as the store holds it.
pub(crate) fn a_file() -> Stored {
    Stored {
        file: id(500),
        name: "export.csv".to_owned(),
        media_type: "text/csv".to_owned(),
        bytes: Bytes::new(120).unwrap(),
        sha256: "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08".to_owned(),
    }
}

/// Returns `card` moved into `role` by the log alone, as the platform's move would leave it.
pub(crate) fn in_role(card: &Card, role: wire::board::Role) -> Card {
    Card {
        role: Open::Known(role),
        ..card.clone()
    }
}

/// Returns `card` with an engineer's yes, as `accept` leaves a card that has no brief.
pub(crate) fn accepted(card: Card) -> Card {
    Card {
        decision: Decision::Accepted {
            brief_revision: None,
        },
        ..card
    }
}

/// Returns the code of `refusal`, which the domain made, so that it is a code that this program knows.
pub(crate) fn code_of(refusal: &Refusal) -> Code {
    match refusal.code() {
        Open::Known(code) => code,
        Open::Unknown(written) => panic!("the domain made a refusal of an unknown code: {written}"),
    }
}

/// Returns the code of the refusal that `command` by `caller` meets on the bug in `role`, with the facts `given`.
pub(crate) fn refused(
    command: &Command,
    caller: &Caller,
    role: wire::board::Role,
    given: &Given,
) -> Code {
    let card = in_role(&bug().0, role);
    let refusal = decide(Some(&card), command, caller, given, now()).unwrap_err();
    assert!(!refusal.to_string().is_empty(), "{command:?}");
    code_of(&refusal)
}

/// Returns a declared tag with no effect but those given.
pub(crate) fn declared() -> Declared {
    Declared {
        group: None,
        setters: Vec::new(),
        route: None,
        card_type: None,
        acceptance: None,
        hold: None,
        runner: None,
        requires: Vec::new(),
    }
}

/// Returns the given facts under a policy that declares the tag `paused` with a hold of turns, as every policy does that the board takes.
pub(crate) fn pausable() -> Given {
    let paused = Declared {
        hold: Some(Hold { what: Stops::Turns }),
        ..declared()
    };
    Given {
        tags: [("paused".parse().unwrap(), paused)].into(),
        ..given()
    }
}

/// Returns `card` once the engineer paused it, now, for no reason.
pub(crate) fn paused(card: Card) -> Card {
    let pause = Command::Pause(Pause { reason: None });
    let written = decide(Some(&card), &pause, &engineer(), &pausable(), now()).unwrap();
    written.iter().fold(card, |card, line| {
        evolve(Some(card), &entry(99, &engineer(), now(), &line.event)).unwrap()
    })
}

/// Returns `card` once an investigation that may read private data commented on it for the reporter, as comment 25: it is held for the card's engineer, and an ask waits on it.
pub(crate) fn holding(card: &Card) -> Card {
    let comment = Command::Comment(Comment {
        comment: id(25),
        body: "The customer has no policy.".to_owned(),
        to: Some(Addressee::Reporter),
        private: None,
        reply_to: None,
    });
    let private_too = Given {
        may_read: MayRead {
            investigate: Classification::Restricted,
            ..INTERNAL_ALONE
        },
        ..given()
    };
    let by = turn(Kind::Investigate, Attempt::Live);
    let written = decide(Some(card), &comment, &by, &private_too, now()).unwrap();
    folded(card, &by, written).1
}

/// Returns `card` once a build's turn asked the consult numbered `n` on it.
pub(crate) fn consulted(card: Card, n: u128) -> Card {
    let consult = Command::Consult(Consult {
        consult: id(n),
        question: "Does any export of this year hold a policy with no end date?".to_owned(),
    });
    let build = turn(Kind::Build, Attempt::Live);
    apply(Some(card), &consult, &build, now(), &mut 30)
        .0
        .unwrap()
}

/// Returns what `command` by `caller` writes on `card`, and the card that it folds into; or the code of its refusal.
pub(crate) fn decided(
    card: &Card,
    command: &Command,
    caller: &Caller,
) -> Result<(Vec<Event>, Card), Code> {
    let lines = decide(Some(card), command, caller, &given(), now())
        .map_err(|refusal| code_of(&refusal))?;
    Ok(folded(card, caller, lines))
}

/// Returns the events of `lines`, which `caller` wrote about `card`, and the card that they fold into, their entries numbered from 20.
pub(crate) fn folded(card: &Card, caller: &Caller, lines: Vec<Written>) -> (Vec<Event>, Card) {
    let events: Vec<Event> = lines.into_iter().map(|line| line.event).collect();
    let card = events
        .iter()
        .zip(20_u64..)
        .fold(card.clone(), |card, (event, seq)| {
            evolve(Some(card), &entry(seq, caller, now(), event)).unwrap()
        });
    (events, card)
}

/// Returns what the platform's move into `to` for `why` writes on `card`, and the card that it folds into; or the code of its refusal.
pub(crate) fn platform_decided(
    card: &Card,
    to: wire::board::Role,
    why: Why,
) -> Result<(Vec<Event>, Card), Code> {
    let platform = Caller::Platform { actor: id(70) };
    let lines = decide_platform(card, &PlatformCommand::Move { to, why }, &given())
        .map_err(|refusal| code_of(&refusal))?;
    Ok(folded(card, &platform, lines))
}
