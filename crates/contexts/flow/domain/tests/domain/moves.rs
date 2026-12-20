// SPDX-License-Identifier: Apache-2.0
//! The platform's moves that a yes, a no or a duplicate link calls for, each following its line (of the log) once, and the hand-on that a lost turn owes, once.

use firstorder_flow_domain::{Begin, Situation, Step, next_step};
use wire::Open;
use wire::access::Kind;
use wire::board::{Grounds, Holder, Role, Why};
use wire::flow::{Ending, Occasion};

use crate::fixtures::{
    Log, at, duplicate, ended, moved, person, platform, sample, session, situation, started, turn,
    unlinked,
};

/// Returns a log in which an investigation ran its first turn in session 1.
fn investigated() -> Log {
    Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
}

/// Returns the step that moves a card into `to`, for `why`.
fn moving(to: Role, why: Why) -> Step {
    Step::Move { to, why }
}

/// Returns the step that begins turn 2 in session `s`, of `kind`, for `occasion`.
fn second(s: u32, kind: Kind, occasion: Occasion) -> Step {
    Step::Begin(Begin {
        turn: turn(2),
        session: session(s),
        kind,
        occasion,
    })
}

/// The platform's move that a yes, a no or a duplicate link calls for follows its line (of the log) once, while the card stands short of the gate and no person holds it; the duplicate's move ends with its link.
///
/// Scenario: an investigated card in waiting for a yes is accepted; declined; accepted while a person holds it; accepted while no one does; accepted, moved by the program into waiting to start, and moved back into intake by a person at noon; accepted and then opened again into intake; accepted while it stands in working. An investigated card in intake is linked as a duplicate by link 1; then link 1 is removed; or link 2 is removed instead. Each is asked its step a minute after noon. Last, the run of a card accepted and then closed is read.
///
/// Expected behavior:
/// - the accepted card moves into waiting to start, for `accepted`; the declined one into dropped, for `declined`; the duplicate into dropped, for `duplicate`;
/// - the duplicate whose link was removed waits for no time; the one whose other link was removed moves into dropped, for `duplicate`;
/// - the card that a person holds waits for no time; the one that no one holds moves for `accepted`;
/// - the card moved back begins the investigation's second turn, for the news of its move; once opened again, the card begins its reopen's turn; the card in working begins a build's first session: none moves for the yes;
/// - an accepted card that then closed owes no move.
#[test]
fn the_platforms_move_follows_its_line_of_the_log_once() {
    let held = |holder| Situation {
        holder: Open::Known(holder),
        ..situation(Role::WaitingForYes)
    };
    let accepted = investigated().person(0, sample("card.accepted"));
    let cases: [Case; 7] = [
        (
            "accepted",
            accepted.clone(),
            situation(Role::WaitingForYes),
            moving(Role::WaitingToStart, Why::Accepted),
        ),
        (
            "declined",
            investigated().person(0, sample("card.declined")),
            situation(Role::WaitingForYes),
            moving(Role::Dropped, Why::Declined),
        ),
        (
            "held by a person",
            accepted.clone(),
            held(person()),
            Step::Wait { until: None },
        ),
        (
            "held by no one",
            accepted.clone(),
            held(Holder::NoOne),
            moving(Role::WaitingToStart, Why::Accepted),
        ),
        (
            "moved, and moved back",
            accepted
                .clone()
                .program(platform(
                    Role::WaitingForYes,
                    Role::WaitingToStart,
                    Why::Accepted,
                ))
                .person(0, moved(Role::WaitingToStart, Role::Intake, Grounds::Own)),
            situation(Role::Intake),
            second(1, Kind::Investigate, Occasion::News),
        ),
        (
            "opened again",
            accepted.clone().person(0, sample("card.reopened")),
            situation(Role::Intake),
            second(1, Kind::Investigate, Occasion::Reopened),
        ),
        (
            "past the gate",
            accepted.clone(),
            situation(Role::Working),
            second(2, Kind::Build, Occasion::First),
        ),
    ];

    for (name, log, card, expected) in cases.into_iter().chain(duplicates()) {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
    assert_eq!(
        accepted.person(0, sample("card.closed")).run().follows,
        None
    );
}

/// One case of the platform's moves: its name, its log, its situation, and the step that it expects.
type Case = (&'static str, Log, Situation, Step);

/// Returns the cases of a duplicate link: added; added and removed; added, with another link removed.
fn duplicates() -> [Case; 3] {
    let linked = investigated().person(0, duplicate(1));
    [
        (
            "a duplicate",
            linked.clone(),
            situation(Role::Intake),
            moving(Role::Dropped, Why::Duplicate),
        ),
        (
            "a duplicate whose link was removed",
            linked.clone().person(0, unlinked(1)),
            situation(Role::Intake),
            Step::Wait { until: None },
        ),
        (
            "a duplicate whose other link was removed",
            linked.person(0, unlinked(2)),
            situation(Role::Intake),
            moving(Role::Dropped, Why::Duplicate),
        ),
    ]
}

/// A turn that ended lost hands its card on to a person once, whoever holds the card, and the next turn's loss hands it on again.
///
/// Scenario: a build's first turn ends lost on a card in working that a person then took; the program hands the card on, and it stands in needs a person; a person comments, and the build's second turn starts and ends lost.
///
/// Expected behavior:
/// - after the first loss, the step hands the card on, for turn 1, though a person holds it;
/// - once handed on, the card waits for no time;
/// - after the second loss, the step hands it on again, for turn 2.
#[test]
fn a_lost_turn_hands_its_card_on_once() {
    let lost = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(ended(1, 1, Ending::Lost));
    let taken = Situation {
        holder: Open::Known(person()),
        ..situation(Role::Working)
    };
    let handed = lost.clone().program(sample("card.handed_on"));
    let again = handed
        .clone()
        .person(0, sample("comment.added"))
        .program(started(2, 1, Kind::Build))
        .program(ended(2, 1, Ending::Lost));

    assert_eq!(
        next_step(&lost.run(), &taken, at(60)),
        Step::HandOn { turn: turn(1) }
    );
    assert_eq!(
        next_step(&handed.run(), &situation(Role::NeedsPerson), at(60)),
        Step::Wait { until: None }
    );
    assert_eq!(
        next_step(&again.run(), &situation(Role::NeedsPerson), at(60)),
        Step::HandOn { turn: turn(2) }
    );
}
