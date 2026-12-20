// SPDX-License-Identifier: Apache-2.0
//! The gate, as the step reads it: no build begins on a card that carries no yes where its type waits for one, and an ungated card is investigated and never built.

use firstorder_flow_domain::{Begin, Decided, Gate, Situation, Step, next_step};
use wire::access::Kind;
use wire::board::Role;
use wire::flow::{Ending, Occasion};

use crate::fixtures::{Log, at, ended, sample, session, situation, started, turn};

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
