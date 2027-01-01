// SPDX-License-Identifier: Apache-2.0
//! The lines of a card's turn, given to an act in a unit that its caller opened: each written as given, in order, by the platform's actor, through the store run as the platform's database role, and by no store run as the callers'.

use std::collections::BTreeMap;

use firstorder_board_application::{
    Act, Card, Failure, Store, TurnLine, act, begin, finish, lock, replay,
};
use wire::Open;
use wire::access::{Classification, Kind};
use wire::board::{ActorId, ConsultId, ConsultUnanswered, Seq, UnansweredWhy, Via};
use wire::flow::{
    AttemptClaimed, AttemptLost, AttemptNumber, AttemptStarted, CardHandedOn, Ending, Loss,
    Occasion, SessionNumber, Spend, TurnEnded, TurnNumber, TurnStarted, TurnStopping, UsdMicros,
};
use wire::log::Event;

use super::folded;
use crate::given::{card, create, head, judging, kept, platforms, sent};

/// Returns the platform's actor.
fn platform() -> ActorId {
    ActorId::numbered(0xf001)
}

/// Returns the spend of `n` millionths of a US dollar.
fn spend(n: u64) -> Spend {
    Spend {
        usd_micros: UsdMicros::new(n).unwrap(),
    }
}

/// Returns the lines of a whole turn, a line of each case, with the event that each is to write: it starts; a pool claims its first attempt, which is heard to run and crashes; the program asks its second to stop, led to it by the line `cause`; it ends, stopped; the card is handed on; and a consult, which no card here holds, goes unanswered.
fn whole(cause: Option<Seq>) -> [(TurnLine, Event); 8] {
    let turn = TurnNumber::FIRST;
    let attempt = AttemptNumber::FIRST;
    let started = TurnStarted {
        turn,
        session: SessionNumber::FIRST,
        kind: Open::Known(Kind::Build),
        occasion: Open::Known(Occasion::First),
        may_read: Some(Open::Known(Classification::Internal)),
    };
    let claimed = AttemptClaimed {
        turn,
        attempt,
        pool: "default".parse().unwrap(),
        runner: "runner-1".parse().unwrap(),
    };
    let heard = AttemptStarted { turn, attempt };
    let lost = AttemptLost {
        turn,
        attempt,
        how: Open::Known(Loss::Crashed),
        spend: Some(spend(750_000)),
    };
    let stopping = TurnStopping {
        turn,
        attempt: attempt.next(),
    };
    let ended = TurnEnded {
        turn,
        attempt: attempt.next(),
        how: Open::Known(Ending::Stopped),
        spend: spend(1_250_000),
        read_through: None,
    };
    let handed_on = CardHandedOn {
        reason: "The turn was lost.".to_owned(),
    };
    let unanswered = ConsultUnanswered {
        consult: ConsultId::numbered(0xc001),
        why: UnansweredWhy::NoSlot.into(),
    };
    [
        (
            TurnLine::Started(started.clone()),
            Event::TurnStarted(started),
        ),
        (
            TurnLine::Claimed(claimed.clone()),
            Event::AttemptClaimed(claimed),
        ),
        (TurnLine::Heard(heard), Event::AttemptStarted(heard)),
        (TurnLine::Lost(lost.clone()), Event::AttemptLost(lost)),
        (
            TurnLine::Stopping {
                line: stopping.clone(),
                cause,
            },
            Event::TurnStopping(stopping),
        ),
        (TurnLine::Ended(ended.clone()), Event::TurnEnded(ended)),
        (
            TurnLine::HandedOn(handed_on.clone()),
            Event::CardHandedOn(handed_on),
        ),
        (
            TurnLine::Unanswered(unanswered.clone()),
            Event::ConsultUnanswered(unanswered),
        ),
    ]
}

/// Returns the act that writes `lines` on `card`, by the platform's actor.
fn turn<'a>(card: &'a Card, lines: &'a [TurnLine]) -> Act<'a> {
    Act::Turn {
        card,
        lines,
        actor: platform(),
    }
}

/// A turn's lines are written as flow gives them, in the order given, by the platform's actor through the engine, and change nothing of the card but its revision, the line that its turn began by and what that turn began under.
///
/// Scenario: a person creates the card 1; through the store run as the platform's database role, a unit locks the card, and acts a line of each of the eight kinds that flow gives, the stopping led to by the card's creation; then, on the card as that act handed it back, the turn's start once more; the unit finishes.
///
/// Expected behavior:
/// - the first act writes eight lines, `turn.started`, `attempt.claimed`, `attempt.started`, `attempt.lost`, `turn.stopping`, `turn.ended`, `card.handed_on` and `consult.unanswered`, each saying what it was given, in that order, at the card's next eight revisions, by the platform's actor through the engine;
/// - the stopping's cause is the creation, and no other line has one;
/// - the second act writes one line, at the revision after those;
/// - the store reads the card that the second act handed back: the card as it was, nine revisions on, whose turn, a build's, began by the last of the nine lines and under internal data; and a replay finds no card that differs from the fold of its lines.
#[tokio::test]
async fn a_turns_lines_are_written_as_flow_gives_them() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let created = head(&store).await;
    let judging = judging(&["main"]);
    let engines = platforms(&empty);
    let (lines, events): (Vec<TurnLine>, Vec<Event>) = whole(created).into_iter().unzip();

    let unit = begin(&engines).await.unwrap();
    let (unit, read) = lock(&engines, unit, card(1)).await.unwrap();
    let locked = folded(read);
    let (unit, written) = act(&engines, unit, &judging, turn(&locked, &lines))
        .await
        .unwrap();
    let written = written.unwrap();
    let after_turn = written.card.clone().unwrap();
    let (unit, again) = act(&engines, unit, &judging, turn(&after_turn, &lines[..1]))
        .await
        .unwrap();
    let again = again.unwrap();
    finish(&engines, unit).await.unwrap();
    let kept_card = folded(store.read_card(card(1)).await.unwrap());
    let replayed = replay(&store).await.unwrap();
    empty.remove().await.unwrap();

    let wrote: Vec<Event> = written.entries.iter().map(|e| e.event.clone()).collect();
    let causes: Vec<Option<Seq>> = written.entries.iter().map(|e| e.cause).collect();
    let revisions: Vec<u32> = written
        .entries
        .iter()
        .chain(&again.entries)
        .map(|e| e.spot.unwrap().revision.get())
        .collect();
    let first = locked.revision.get() + 1;
    assert_eq!(wrote, events);
    assert!(created.is_some());
    assert_eq!(causes, [None, None, None, None, created, None, None, None]);
    assert_eq!(revisions, (first..first + 9).collect::<Vec<_>>());
    for entry in &written.entries {
        assert_eq!(
            (entry.actor, &entry.via),
            (platform(), &Open::Known(Via::Engine)),
            "{entry:?}"
        );
    }
    let last = again.card.unwrap();
    let began = BTreeMap::from([(TurnNumber::FIRST, again.entries[0].seq)]);
    assert_eq!((&kept_card, &last.turns), (&last, &began));
    assert_eq!(last.began_under.build, Classification::Internal);
    assert_eq!(
        Card {
            revision: locked.revision,
            turns: locked.turns.clone(),
            began_under: locked.began_under,
            ..last
        },
        locked
    );
    assert_eq!(replayed.drifted, Vec::new());
}

/// Only the platform's database role writes a line of a turn: the same act through the store run as the callers' fails, whichever kind it is, and keeps nothing.
///
/// Scenario: a person creates the card 1; for each of the eight kinds of line that flow gives, a unit of the store run as the callers' database role locks the card, and acts that one line; then a unit of the store run as the platform's does the same.
///
/// Expected behavior:
/// - each act as the callers' fails `Corrupt`, with the code of a right not held, `42501`;
/// - after the eight, the log's head is where it was;
/// - each act as the platform's writes its line.
#[tokio::test]
async fn a_turns_lines_are_the_platforms_database_roles_alone_to_write() {
    let empty = kept(&["main"]).await;
    let callers = empty.store();
    sent(&callers, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&callers).await;
    let judging = judging(&["main"]);
    let engines = platforms(&empty);
    let lines = whole(None);

    let mut refused = Vec::new();
    for (line, _) in &lines {
        let unit = begin(&callers).await.unwrap();
        let (unit, read) = lock(&callers, unit, card(1)).await.unwrap();
        let locked = folded(read);
        let tried = act(
            &callers,
            unit,
            &judging,
            turn(&locked, std::slice::from_ref(line)),
        );
        refused.push(tried.await.err());
    }
    let after = head(&callers).await;
    let mut wrote = Vec::new();
    for (line, _) in &lines {
        let unit = begin(&engines).await.unwrap();
        let (unit, read) = lock(&engines, unit, card(1)).await.unwrap();
        let locked = folded(read);
        let one = turn(&locked, std::slice::from_ref(line));
        let (unit, written) = act(&engines, unit, &judging, one).await.unwrap();
        finish(&engines, unit).await.unwrap();
        wrote.extend(written.unwrap().entries.into_iter().map(|e| e.event));
    }
    empty.remove().await.unwrap();

    let not_held = Failure::Corrupt("Postgres failed with `42501`.".to_owned());
    assert_eq!(refused, vec![Some(not_held); 8]);
    assert_eq!(after, before);
    assert_eq!(wrote, lines.map(|(_, event)| event));
}
