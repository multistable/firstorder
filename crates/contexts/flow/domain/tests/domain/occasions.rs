// SPDX-License-Identifier: Apache-2.0
//! The occasions of a turn and the session that it begins in: the telling of a decline, an opening again, a first session and news that wakes, each in the session of its kind with the greatest number, or a new one.

use firstorder_flow_domain::{Begin, Decided, Situation, Step, next_step};
use wire::Open;
use wire::access::Kind;
use wire::board::Role;
use wire::flow::{Ending, Occasion};

use crate::fixtures::{Log, at, begun, ended, person, sample, session, situation, started, turn};

/// Returns the step that begins turn `n` in session `s`, of `kind`, for `occasion`.
fn begin(n: u32, s: u32, kind: Kind, occasion: Occasion) -> Step {
    Step::Begin(Begin {
        turn: turn(n),
        session: session(s),
        kind,
        occasion,
    })
}

/// Returns a log in which an investigation ran its first turn in session 1, and a build its second in session 2.
fn built() -> Log {
    Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Stopped))
        .program(started(2, 2, Kind::Build))
        .program(ended(2, 1, Ending::Stopped))
}

/// Each occasion begins the turn that it owes, of the kind that the card's role gives, the first that holds of a decline to tell, a reopen, a first session and news that wakes.
///
/// Scenario: a card in intake that no turn worked; a card in working, with a yes, whose investigation alone ran; an investigated card declined and dropped, with a person's comment after; a built card opened again into working, with a comment after; an investigated card opened again into intake; a built card that a lost turn handed on to a person, who then commented. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - the card in intake begins an investigation's first session, as turn 1 in session 1;
/// - the card in working begins a build's first session, as turn 2 in session 2;
/// - the dropped card begins turn 2, to tell its decline, in the investigation's session 1;
/// - the card opened into working begins turn 3, for its reopen, in the build's session 2, over the comment;
/// - the card opened into intake begins turn 2, for its reopen, in the investigation's session 1;
/// - the card that needs a person begins turn 3, of the kind that acted last, a build, for the news, in session 2.
#[test]
fn each_occasion_begins_the_turn_that_it_owes() {
    let investigated = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Stopped));
    let cases: [(&str, Log, Situation, Step); 6] = [
        (
            "a card that no turn worked",
            Log::default(),
            situation(Role::Intake),
            begin(1, 1, Kind::Investigate, Occasion::First),
        ),
        (
            "a card past the gate",
            investigated.clone(),
            situation(Role::Working),
            begin(2, 2, Kind::Build, Occasion::First),
        ),
        (
            "a declined card",
            investigated
                .clone()
                .person(0, sample("card.declined"))
                .program(sample("card.moved"))
                .person(5, sample("comment.added")),
            situation(Role::Dropped),
            begin(2, 1, Kind::Investigate, Occasion::Declined),
        ),
        (
            "a card opened again into working",
            built()
                .person(0, sample("card.reopened"))
                .person(5, sample("comment.added")),
            situation(Role::Working),
            begin(3, 2, Kind::Build, Occasion::Reopened),
        ),
        (
            "a card opened again into intake",
            investigated.person(0, sample("card.reopened")),
            situation(Role::Intake),
            begin(2, 1, Kind::Investigate, Occasion::Reopened),
        ),
        (
            "a card that needs a person",
            built()
                .program(started(3, 2, Kind::Build))
                .program(ended(3, 1, Ending::Lost))
                .program(sample("card.handed_on"))
                .person(0, sample("comment.added")),
            situation(Role::NeedsPerson),
            begin(4, 2, Kind::Build, Occasion::News),
        ),
    ];

    for (name, log, card, expected) in cases {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
}

/// A turn for a decline or a reopen pays what its line owed once; a decline is told only on a closed card that the program holds, and that a turn acted on.
///
/// Scenario: an investigated card is declined and dropped, and its telling turn begins and ends; a built card is opened again into working, and its reopen's turn begins and ends; a card that no turn worked is declined and dropped; an investigated card is declined and dropped, and a person holds it; an investigated card in working, gated, is declined. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - the dropped card closes its run once its decline was told;
/// - the reopened card waits for no time once its reopen's turn ended;
/// - the card that no turn acted on, and the card that a person holds, each close their run;
/// - the card in working waits for no time: it is open, and carries a no.
#[test]
fn a_turn_for_a_decline_or_a_reopen_pays_what_its_line_owed_once() {
    let told = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Stopped))
        .person(0, sample("card.declined"))
        .program(sample("card.moved"))
        .program(begun(2, 1, Kind::Investigate, Occasion::Declined))
        .program(ended(2, 1, Ending::Stopped));
    let reopened = built()
        .person(0, sample("card.reopened"))
        .program(begun(3, 2, Kind::Build, Occasion::Reopened))
        .program(ended(3, 1, Ending::Stopped));
    let untold = Log::default()
        .person(0, sample("card.declined"))
        .program(sample("card.moved"));
    let declined = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Stopped))
        .person(0, sample("card.declined"));
    let taken = Situation {
        holder: Open::Known(person()),
        ..situation(Role::Dropped)
    };
    let refused = Situation {
        decided: Decided::No,
        ..situation(Role::Working)
    };

    assert_eq!(
        next_step(&told.run(), &situation(Role::Dropped), at(60)),
        Step::Close
    );
    assert_eq!(
        next_step(&reopened.run(), &situation(Role::Working), at(60)),
        Step::Wait { until: None }
    );
    assert_eq!(
        next_step(&untold.run(), &situation(Role::Dropped), at(60)),
        Step::Close
    );
    assert_eq!(
        next_step(
            &declined.clone().program(sample("card.moved")).run(),
            &taken,
            at(60)
        ),
        Step::Close
    );
    assert_eq!(
        next_step(&declined.run(), &refused, at(60)),
        Step::Wait { until: None }
    );
}

/// A turn begins in the session of its kind with the greatest number, or in a new one numbered past every session of the card.
///
/// Scenario: an investigation ran turns in sessions 1 and 3, and a person then commented; the card is asked its step in intake, and in working with a yes, a minute after noon.
///
/// Expected behavior:
/// - in intake, turn 3 begins for the news in session 3, the investigation's with the greatest number;
/// - in working, turn 3 begins a build's first session as session 4, past session 3.
#[test]
fn a_turn_begins_in_the_greatest_session_of_its_kind_or_one_past_every_session() {
    let run = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Stopped))
        .program(started(2, 3, Kind::Investigate))
        .program(ended(2, 1, Ending::Stopped))
        .person(0, sample("comment.added"))
        .run();

    assert_eq!(
        next_step(&run, &situation(Role::Intake), at(60)),
        begin(3, 3, Kind::Investigate, Occasion::News)
    );
    assert_eq!(
        next_step(&run, &situation(Role::Working), at(60)),
        begin(3, 4, Kind::Build, Occasion::First)
    );
}
