// SPDX-License-Identifier: Apache-2.0
//! What an organisation's pause makes of a card's step, row by row of the table.

use firstorder_flow_domain::{Begin, Situation, Step};
use wire::access::Kind;
use wire::board::{Role, Why};
use wire::flow::{Ending, Occasion};

use crate::fixtures::{
    Log, at, attempt, begun, declined, ended, into, next_step, paused, sample, seq, session,
    situation, started, stopping, turn,
};

/// An organisation's pause stops a turn that is going, a closed card's telling too, and changes no other step: what people did to a card is still taken, and a turn that is owed is decided as ever, since it is its offer that the pause keeps back.
///
/// Scenario: in a paused organisation, a minute after noon, an investigated card's build is going; an investigated card that was declined and dropped has its telling going; an investigated card's build is stopping; an investigated card short of the gate was accepted, and is offered `accepted`; a done card owes nothing; and a card in intake was worked by no turn.
///
/// Expected behavior:
/// - the build and the telling are stopped, turn 2 at its first attempt, each for the line (of the log) that paused the organisation;
/// - the stopping turn waits for its end;
/// - the accepted card is moved into waiting to start, and the done card retires its run;
/// - the card in intake is to begin its first turn, an investigation.
#[test]
fn a_pause_stops_a_going_turn_and_changes_no_other_step() {
    let investigated = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed));
    let build = investigated.clone().program(started(2, 2, Kind::Build));
    let telling = investigated
        .clone()
        .person(0, sample("card.declined"))
        .program(begun(2, 1, Kind::Investigate, Occasion::Declined));
    let accepted = Situation {
        offered: vec![into(Role::WaitingToStart, Why::Accepted)],
        ..situation(Role::WaitingForYes)
    };
    let decided = |log: Log, card| next_step(&log.run(), &paused(card), at(60));

    let stop = Step::Stop {
        turn: turn(2),
        attempt: attempt(1),
        cause: Some(seq(40)),
    };
    assert_eq!(decided(build.clone(), situation(Role::Working)), stop);
    assert_eq!(decided(telling, declined(Role::Dropped)), stop);
    assert_eq!(
        decided(build.program(stopping(2, 1)), situation(Role::Working)),
        Step::Wait { until: None }
    );
    let heard_yes = investigated.clone().person(0, sample("card.accepted"));
    assert_eq!(
        decided(heard_yes, accepted),
        Step::Move {
            to: Role::WaitingToStart,
            why: Why::Accepted,
        }
    );
    assert_eq!(decided(investigated, situation(Role::Done)), Step::Retire);
    assert_eq!(
        decided(Log::default(), situation(Role::Intake)),
        Step::Begin(Begin {
            turn: turn(1),
            session: session(1),
            kind: Kind::Investigate,
            occasion: Occasion::First,
        })
    );
}
