// SPDX-License-Identifier: Apache-2.0
//! The states (of a card) that wait for people: each is asked for on a card that its lines bring there, and then the engine advances the card, and waits.

use std::num::NonZeroU32;

use board_ports::Line;
use flow_application::Advanced;
use wire::Sample;
use wire::access::Kind;
use wire::board::{AskPut, CardId, CardMoved, CardTaken, Grounds, PolicyNumber, Role, Via};
use wire::flow::{CardHandedOn, Ending, PolicyRow, StateCode, WaitsOn};
use wire::log::Event;

use super::{known, looked_at, tagged};
use crate::engine::advance::{accepted, investigation, platform};
use crate::engine::claims::begun;
use crate::engine::line;
use StateCode::{
    Asked, AwaitsSignoff, AwaitsYes, HandedOn, HeldByTag, Landing, NoYes, NobodyAccepts,
    NothingNew, Paused, PutToAPerson, Quarantined, Taken,
};

/// Returns the move of `card` from `from` into `to` that its agent makes, which is no news.
fn moved(card: CardId, from: Role, to: Role) -> Line {
    let moved = CardMoved {
        from: from.into(),
        to: to.into(),
        grounds: Grounds::Own,
    };
    Line {
        actor: platform(),
        via: Via::Turn,
        ..line(card, Event::CardMoved(moved))
    }
}

/// Returns the lines of a build of `card`, accepted, that did its work, and its agent's move of the card from working into `to` after, where there is one.
fn built(card: CardId, to: Option<Role>) -> Vec<Line> {
    let done = investigation(card, Ending::Completed).map(|mut line| {
        if let Event::TurnStarted(started) = &mut line.event {
            started.kind = Kind::Build.into();
        }
        line
    });
    let begins = [accepted(card), moved(card, Role::Intake, Role::Working)];
    let after = to.map(|to| moved(card, Role::Working, to));
    begins.into_iter().chain(done).chain(after).collect()
}

/// Returns the line of the program's hand-on of `card`.
fn handed_on(card: CardId) -> Line {
    let reason = "The agent ran out of time.".to_owned();
    Line {
        actor: platform(),
        via: Via::Engine,
        ..line(card, Event::CardHandedOn(CardHandedOn { reason }))
    }
}

/// A state (of a card) that waits for people, the lines that bring a new card to it, whom it waits on, and what in the policy decides it.
type Scene = (
    StateCode,
    fn(CardId) -> Vec<Line>,
    WaitsOn,
    Option<&'static str>,
);

/// Each state of a card that only a person's act, or anyone's words, takes it out of.
const SCENES: [Scene; 13] = [
    (
        Taken,
        |card| {
            let taken = CardTaken::samples().swap_remove(0);
            vec![line(card, Event::CardTaken(taken))]
        },
        WaitsOn::Engineer,
        None,
    ),
    (
        Paused,
        |card| looked_at(card, [tagged(card, "paused")]),
        WaitsOn::Engineer,
        Some("paused"),
    ),
    (
        Quarantined,
        |card| looked_at(card, [tagged(card, "quarantined")]),
        WaitsOn::Engineer,
        Some("quarantined"),
    ),
    (
        HeldByTag,
        |card| looked_at(card, [tagged(card, "night")]),
        WaitsOn::Engineer,
        Some("night"),
    ),
    (
        AwaitsYes,
        |card| looked_at(card, []),
        WaitsOn::Engineer,
        Some("feature"),
    ),
    (
        NobodyAccepts,
        |card| looked_at(card, [tagged(card, "frozen")]),
        WaitsOn::Engineer,
        Some("frozen"),
    ),
    (
        NoYes,
        |card| looked_at(card, [moved(card, Role::Intake, Role::Working)]),
        WaitsOn::Engineer,
        None,
    ),
    (
        PutToAPerson,
        |card| vec![moved(card, Role::Intake, Role::NeedsPerson)],
        WaitsOn::Engineer,
        None,
    ),
    (
        Asked,
        |card| {
            let ask = AskPut::samples().swap_remove(0);
            looked_at(card, [line(card, Event::AskPut(ask))])
        },
        WaitsOn::Reporter,
        None,
    ),
    (
        HandedOn,
        |card| {
            let late = investigation(card, Ending::OverDeadline);
            late.into_iter().chain([handed_on(card)]).collect()
        },
        WaitsOn::Anyone,
        None,
    ),
    (NothingNew, |card| built(card, None), WaitsOn::Anyone, None),
    (
        AwaitsSignoff,
        |card| built(card, Some(Role::AwaitingSignoff)),
        WaitsOn::Engineer,
        None,
    ),
    (
        Landing,
        |card| built(card, Some(Role::Landing)),
        WaitsOn::Engineer,
        None,
    ),
];

/// A card that waits for people is told so where the engine's next step of it is to wait for a line (of the log), and is told whom it waits on by their role, and by which row of the policy where one decides it.
///
/// Scenario: a card is brought to each state of [`SCENES`] by its lines: taken; held by the tags `paused`, `quarantined` and `night`; looked at, with no yes; barred by the tag `frozen`; moved into working with no yes; put to a person; asking its reporter; handed on; built; and built and moved to await a sign-off, and to land. Grace asks why each waits, and the engine advances it.
///
/// Expected behavior:
/// - each is told by the code, the role and the policy's id that stand beside its lines, the id with the number of the policy in force, the second;
/// - each then waits, for no time.
#[tokio::test]
async fn a_card_that_waits_for_people_is_told_so_and_the_engine_waits_for_a_line() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;

    let mut seen = Vec::new();
    for (_, lines, ..) in SCENES {
        let card = program.card_of(lines).await;
        let why = program.why(card).await;
        let whom = why.waits_on.map(known);
        let advanced = program.advances(card).await;
        seen.push((known(why.code), whom, why.policy, advanced));
    }
    program.both.remove().await;

    let expected = SCENES.map(|(code, _, whom, rule)| {
        let policy = rule.map(|id| PolicyRow {
            rule: id.to_owned(),
            number: PolicyNumber::new(NonZeroU32::new(2).unwrap()),
        });
        (code, Some(whom), policy, Advanced::Waits { until: None })
    });
    assert_eq!(seen, expected);
}
