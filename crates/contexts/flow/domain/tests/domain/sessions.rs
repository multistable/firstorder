// SPDX-License-Identifier: Apache-2.0
//! The sessions that a run keeps: opened by the turns that name them, and read through as far as their turns' ends say.

use std::collections::BTreeMap;

use firstorder_flow_domain::{Ended, Session, Turn};
use wire::Open;
use wire::access::Kind;
use wire::flow::{Ending, Occasion};

use crate::fixtures::{at, begun, ended, folded, newer_end, seq, session, started, turn};

/// A start opens the session that it names, of the kind that it names, where the run has none of that number, and marks it by its `seq`; the run keeps each session by its number.
///
/// Scenario: an investigation's first turn starts in session 2 and ends stopped; a second turn starts in session 2 again, at `seq` 3, its start naming a build, and, while it runs, a start of a third turn names session 3, at `seq` 4; the second ends stopped, and a build's turn starts in session 1, at `seq` 6.
///
/// Expected behavior:
/// - the run keeps two sessions: session 1, a build's, and session 2, an investigation's, each having read nothing;
/// - session 2 keeps the kind that opened it, whatever a later start names, and its last start is `seq` 3; session 1's is `seq` 6;
/// - the start that met a running turn opened no session, and marked none.
#[test]
fn a_start_opens_the_session_that_it_names_once() {
    let run = folded(&[
        started(1, 2, Kind::Investigate),
        ended(1, 1, Ending::Stopped),
        started(2, 2, Kind::Build),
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
                    last_start: Some(seq(6)),
                },
            ),
            (
                session(2),
                Session {
                    kind: Open::Known(Kind::Investigate),
                    read_through: None,
                    last_start: Some(seq(3)),
                },
            ),
        ])
    );
}

/// An answering turn opens the session that its start names, where there is none, and leaves every session otherwise where it stood: its start is no session's last start, and its end moves no session's read through.
///
/// Scenario: a card's build runs in session 1, and an answering turn in session 2, which it opens; an investigation's turn then runs in session 2, and another answering turn after it. Each end names the line of its own turn's start as the last that its session read.
///
/// Expected behavior:
/// - session 2 is an investigation's once the first answering turn began, and has no last start and has read nothing, once it ended too;
/// - the investigation's turn gives it both, and the second answering turn leaves both as they were.
#[test]
fn an_answering_turn_leaves_its_session_where_it_stood() {
    let answering = |n| begun(n, 2, Kind::Investigate, Occasion::Consulted);
    let log = [
        started(1, 1, Kind::Build),
        newer_end(1, 1, 1),
        answering(2),
        newer_end(2, 1, 3),
        started(3, 2, Kind::Investigate),
        newer_end(3, 1, 5),
        answering(4),
        newer_end(4, 1, 7),
    ];
    let second = |read_through, last_start| Session {
        kind: Open::Known(Kind::Investigate),
        read_through,
        last_start,
    };

    let seen = [3, 4, 6, 7, 8].map(|lines| {
        let run = folded(log.get(..lines).unwrap());
        run.sessions[&session(2)].clone()
    });

    let looked_at = second(Some(seq(5)), Some(seq(5)));
    assert_eq!(
        seen,
        [
            second(None, None),
            second(None, None),
            looked_at.clone(),
            looked_at.clone(),
            looked_at,
        ]
    );
}

/// The first end of the running attempt settles its turn, and no end after it changes the turn or its session.
///
/// Scenario: a turn starts in session 1; an end of an attempt that never ran comes, with a result that read through `seq` 3; then the running attempt's end, as stopped, which names no line (of the log); then a second end of the same attempt, with a result that read through `seq` 9.
///
/// Expected behavior:
/// - the end of the attempt that never ran leaves the turn running, and the session having read nothing;
/// - the turn is settled, stopped, with when it asked, since no pool claimed it, and the session has read nothing, after both ends that follow it.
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
            session: session(1),
            occasion: Open::Known(Occasion::First),
            how: Open::Known(Ending::Stopped),
            unclaimed_since: Some(at(0)),
        }))
    );
    assert_eq!(late.sessions[&session(1)].read_through, None);
}

/// An end moves its session's read through only where it names a line (of the log), and an end that names none leaves it where it stood.
///
/// Scenario: a session's first turn ends stopped, naming no line (of the log); its second ends with a result that read through `seq` 4; its third ends stopped, naming none.
///
/// Expected behavior:
/// - after the first end, the session has read nothing;
/// - after the second, it has read through `seq` 4;
/// - after the third, it still has.
#[test]
fn an_end_moves_its_sessions_read_through_only_where_it_names_a_line_of_the_log() {
    let first = [started(1, 1, Kind::Build), ended(1, 1, Ending::Stopped)];
    let second = [started(2, 1, Kind::Build), newer_end(2, 1, 4)];
    let third = [started(3, 1, Kind::Build), ended(3, 1, Ending::Stopped)];
    let read = |ends: &[&[_]]| folded(&ends.concat()).sessions[&session(1)].read_through;

    assert_eq!(read(&[&first]), None);
    assert_eq!(read(&[&first, &second]), Some(seq(4)));
    assert_eq!(read(&[&first, &second, &third]), Some(seq(4)));
}
