// SPDX-License-Identifier: Apache-2.0
//! The sessions that a run keeps: opened by the turns that name them, and read through as far as their turns' ends say.

use firstorder_flow_domain::{Ended, Session, Turn};
use wire::Open;
use wire::access::Kind;
use wire::flow::{Ending, Loss};

use crate::fixtures::{attempt, ended, folded, lost, seq, session, started, turn};

/// A start opens the session that it names, of the kind that it names, where the run has none of that number, and the sessions keep the order in which they opened.
///
/// Scenario: an investigation's first turn starts in session 1 and ends; its second starts in session 1 again, and, while it runs, a start of a third turn names session 3; the second ends, and a build's turn starts in session 2.
///
/// Expected behavior:
/// - the run keeps two sessions: session 1, an investigation's, then session 2, a build's;
/// - the start that met a running turn opened no session.
#[test]
fn a_start_opens_the_session_that_it_names_once() {
    let run = folded(&[
        started(1, 1, Kind::Investigate),
        ended(1, 1, Ending::Stopped, 2),
        started(2, 1, Kind::Investigate),
        started(3, 3, Kind::Investigate),
        ended(2, 1, Ending::Stopped, 5),
        started(4, 2, Kind::Build),
    ]);

    assert_eq!(
        run.sessions,
        [
            Session {
                number: session(1),
                kind: Open::Known(Kind::Investigate),
                read_through: Some(seq(5)),
            },
            Session {
                number: session(2),
                kind: Open::Known(Kind::Build),
                read_through: None,
            },
        ]
    );
}

/// The first end of the running attempt settles its turn and sets its session's read-through, and no end after it changes either.
///
/// Scenario: a turn starts in session 1; the end of an attempt that never ran comes, then its running attempt's end, as stopped, read through line 4; then a second end of the same attempt, as lost, read through line 9.
///
/// Expected behavior:
/// - the end of the attempt that never ran leaves the turn running and the session read through nothing;
/// - the turn is settled, stopped, and the session read through line 4, after both ends that follow it.
#[test]
fn the_first_end_settles_the_turn_and_a_later_end_changes_nothing() {
    let early = folded(&[started(1, 1, Kind::Build), ended(1, 2, Ending::Lost, 3)]);
    let late = folded(&[
        started(1, 1, Kind::Build),
        ended(1, 2, Ending::Lost, 3),
        ended(1, 1, Ending::Stopped, 4),
        ended(1, 1, Ending::Lost, 9),
    ]);

    assert!(matches!(early.turn, Turn::Running(_)), "{:?}", early.turn);
    assert_eq!(early.sessions[0].read_through, None);
    assert_eq!(
        late.turn,
        Turn::Settled(Some(Ended {
            turn: turn(1),
            how: Open::Known(Ending::Stopped),
        }))
    );
    assert_eq!(late.sessions[0].read_through, Some(seq(4)));
}

/// A lost attempt never ends its turn, however many are lost: only an end does.
///
/// Scenario: a turn starts, and seven of its attempts are lost with their pods, one after another.
///
/// Expected behavior:
/// - the turn still runs, at its eighth attempt, with seven counted.
#[test]
fn a_lost_attempt_never_ends_its_turn() {
    let mut log = vec![started(1, 1, Kind::Build)];
    for a in 1..=7 {
        log.push(lost(1, a, Loss::Lost));
    }

    match folded(&log).turn {
        Turn::Running(running) => assert_eq!((running.attempt, running.lost), (attempt(8), 7)),
        Turn::Settled(ended) => panic!("the turn ended: {ended:?}"),
    }
}
