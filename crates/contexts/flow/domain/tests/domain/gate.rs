// SPDX-License-Identifier: Apache-2.0
//! The gate, as the step reads it: no build begins on a card that carries no yes where its type waits for one or says neither, nor ever on an ungated card, in working, landing and needs a person alike; in working and landing an ungated card is investigated. A decline's telling is the one exception, of the kind that acted last.

use firstorder_flow_domain::{Begin, Decided, Gate, Situation, Step, next_step};
use wire::access::Kind;
use wire::board::Role;
use wire::flow::{Ending, Occasion};

use crate::fixtures::{Log, at, declined, ended, sample, session, situation, started, turn};

/// No build begins on a card that carries no yes where its type waits for one, or says neither; an ungated card is investigated, and never built.
///
/// Scenario: a card's investigation ran in session 1 and a person then commented on it; the card is in working, then in landing, of each word on the gate, with each of no decision, a yes and a no, and is asked its step a minute after the comment.
///
/// Expected behavior:
/// - a gated card, or one of no type that its board knows, begins a build's first turn, in session 2, only where it carries a yes, and else waits for no time;
/// - an ungated card begins an investigation's turn for the news, in session 1, whatever was decided.
#[test]
fn no_build_begins_on_a_card_that_carries_no_yes() {
    let run = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
        .person(0, sample("comment.added"))
        .run();
    let build = Step::Begin(Begin {
        turn: turn(2),
        session: session(2),
        kind: Kind::Build,
        occasion: Occasion::First,
    });
    let investigate = Step::Begin(Begin {
        turn: turn(2),
        session: session(1),
        kind: Kind::Investigate,
        occasion: Occasion::News,
    });
    let wait = Step::Wait { until: None };

    for role in [Role::Working, Role::Landing] {
        for (gate, decided, expected) in [
            (Gate::Gated, Decided::Awaited, wait),
            (Gate::Gated, Decided::Yes, build),
            (Gate::Gated, Decided::No, wait),
            (Gate::Untyped, Decided::Awaited, wait),
            (Gate::Untyped, Decided::Yes, build),
            (Gate::Untyped, Decided::No, wait),
            (Gate::Ungated, Decided::Awaited, investigate),
            (Gate::Ungated, Decided::Yes, investigate),
            (Gate::Ungated, Decided::No, investigate),
        ] {
            let card = Situation {
                gate,
                decided,
                ..situation(role)
            };

            assert_eq!(
                next_step(&run, &card, at(60)),
                expected,
                "{role:?}, {gate:?}, {decided:?}"
            );
        }
    }
}

/// Needs a person gives the kind that acted last, and a build only where working would give one; a decline's telling is the one exception: it is of the kind that acted last, and is begun for the occasion `declined`.
///
/// Scenario: a card's investigation ran in session 1 and its build in session 2. A person then commented on it, and it needs a person, of each word on the gate, with each of no decision, a yes and a no. Instead, a person declined it, and it is dropped, gated. Another card's investigation alone ran, in session 1; a person commented on it, and it needs a person, gated, with no decision. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - the card that needs a person begins a build's turn 3 for the news, in session 2, only where it is gated or untyped and carries a yes, and else waits for no time;
/// - the dropped card begins turn 3 in session 2 to tell the decline, of the kind that acted last, a build;
/// - the investigated card begins the investigation's turn 2 for the news, in session 1, though it carries no yes.
#[test]
fn needs_a_person_builds_only_where_working_would_and_a_telling_is_of_the_kind_that_acted_last() {
    let built = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
        .program(started(2, 2, Kind::Build))
        .program(ended(2, 1, Ending::Completed));
    let commented = built.clone().person(0, sample("comment.added")).run();
    let news = Step::Begin(Begin {
        turn: turn(3),
        session: session(2),
        kind: Kind::Build,
        occasion: Occasion::News,
    });
    let wait = Step::Wait { until: None };

    for (gate, decided, expected) in [
        (Gate::Gated, Decided::Awaited, wait),
        (Gate::Gated, Decided::Yes, news),
        (Gate::Gated, Decided::No, wait),
        (Gate::Untyped, Decided::Awaited, wait),
        (Gate::Untyped, Decided::Yes, news),
        (Gate::Untyped, Decided::No, wait),
        (Gate::Ungated, Decided::Awaited, wait),
        (Gate::Ungated, Decided::Yes, wait),
        (Gate::Ungated, Decided::No, wait),
    ] {
        let card = Situation {
            gate,
            decided,
            ..situation(Role::NeedsPerson)
        };

        assert_eq!(
            next_step(&commented, &card, at(60)),
            expected,
            "{gate:?}, {decided:?}"
        );
    }
    let investigated = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
        .person(0, sample("comment.added"));
    assert_eq!(
        next_step(
            &investigated.run(),
            &Situation {
                decided: Decided::Awaited,
                ..situation(Role::NeedsPerson)
            },
            at(60)
        ),
        Step::Begin(Begin {
            turn: turn(2),
            session: session(1),
            kind: Kind::Investigate,
            occasion: Occasion::News,
        })
    );
    assert_eq!(
        next_step(
            &built.person(0, sample("card.declined")).run(),
            &declined(Role::Dropped),
            at(60)
        ),
        Step::Begin(Begin {
            turn: turn(3),
            session: session(2),
            kind: Kind::Build,
            occasion: Occasion::Declined,
        })
    );
}
