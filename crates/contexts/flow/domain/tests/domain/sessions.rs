// SPDX-License-Identifier: Apache-2.0
//! The sessions that a run keeps: opened by the turns that name them, and read through as far as their turns' ends say.

use std::collections::BTreeMap;

use firstorder_flow_domain::{Ended, Session, Turn};
use wire::Open;
use wire::access::Kind;
use wire::flow::{Ending, Loss};

use crate::fixtures::{attempt, ended, folded, lost, newer_end, seq, session, started, turn};

/// A start opens the session that it names, of the kind that it names, where the run has none of that number, and the run keeps each session by its number.
///
/// Scenario: an investigation's first turn starts in session 2 and ends stopped; its second starts in session 2 again, and, while it runs, a start of a third turn names session 3; the second ends stopped, and a build's turn starts in session 1.
///
/// Expected behavior:
/// - the run keeps two sessions: session 1, a build's, and session 2, an investigation's, each having read nothing;
/// - the start that met a running turn opened no session.
#[test]
fn a_start_opens_the_session_that_it_names_once() {
    let run = folded(&[
        started(1, 2, Kind::Investigate),
        ended(1, 1, Ending::Stopped),
        started(2, 2, Kind::Investigate),
        started(3, 3, Kind::Investigate),
        ended(2, 1, Ending::Stopped),
        started(4, 1, Kind::Build),
    ]);

    assert_eq!(
        run.sessions,
        BTreeMap::from([
            (
                session(1),
                Session {
                    kind: Open::Known(Kind::Build),
                    read_through: None,
                },
            ),
            (
                session(2),
                Session {
                    kind: Open::Known(Kind::Investigate),
                    read_through: None,
                },
            ),
        ])
    );
}

/// The first end of the running attempt settles its turn, and no end after it changes the turn or its session.
///
/// Scenario: a turn starts in session 1; an end of an attempt that never ran comes, with a result that read through line 3; then the running attempt's end, as stopped, which names no line; then a second end of the same attempt, with a result that read through line 9.
///
/// Expected behavior:
/// - the end of the attempt that never ran leaves the turn running, and the session having read nothing;
/// - the turn is settled, stopped, and the session has read nothing, after both ends that follow it.
#[test]
fn the_first_end_settles_the_turn_and_a_later_end_changes_nothing() {
    let early = folded(&[started(1, 1, Kind::Build), newer_end(1, 2, 3)]);
    let late = folded(&[
        started(1, 1, Kind::Build),
        newer_end(1, 2, 3),
        ended(1, 1, Ending::Stopped),
        newer_end(1, 1, 9),
    ]);

    assert!(matches!(early.turn, Turn::Running(_)), "{:?}", early.turn);
    assert_eq!(early.sessions[&session(1)].read_through, None);
    assert_eq!(
        late.turn,
        Turn::Settled(Some(Ended {
            turn: turn(1),
            how: Open::Known(Ending::Stopped),
        }))
    );
    assert_eq!(late.sessions[&session(1)].read_through, None);
}

/// An end moves its session's read through only where it names a line, and an end that names none leaves it where it stood.
///
/// Scenario: a session's first turn ends stopped, naming no line; its second ends with a result that read through line 4; its third ends stopped, naming none.
///
/// Expected behavior:
/// - after the first end, the session has read nothing;
/// - after the second, it has read through line 4;
/// - after the third, it still has.
#[test]
fn an_end_moves_its_sessions_read_through_only_where_it_names_a_line() {
    let first = [started(1, 1, Kind::Build), ended(1, 1, Ending::Stopped)];
    let second = [started(2, 1, Kind::Build), newer_end(2, 1, 4)];
    let third = [started(3, 1, Kind::Build), ended(3, 1, Ending::Stopped)];
    let read = |ends: &[&[_]]| folded(&ends.concat()).sessions[&session(1)].read_through;

    assert_eq!(read(&[&first]), None);
    assert_eq!(read(&[&first, &second]), Some(seq(4)));
    assert_eq!(read(&[&first, &second, &third]), Some(seq(4)));
}

/// A lost attempt never ends its turn, however many are lost: only an end does.
///
/// Scenario: a turn starts, and seven of its attempts crash, one after another.
///
/// Expected behavior:
/// - the turn still runs, at its eighth attempt, with seven counted.
#[test]
fn a_lost_attempt_never_ends_its_turn() {
    let mut log = vec![started(1, 1, Kind::Build)];
    for a in 1..=7 {
        log.push(lost(1, a, Loss::Crashed));
    }

    match folded(&log).turn {
        Turn::Running(running) => assert_eq!((running.attempt, running.crashes), (attempt(8), 7)),
        Turn::Settled(ended) => panic!("the turn ended: {ended:?}"),
    }
}
