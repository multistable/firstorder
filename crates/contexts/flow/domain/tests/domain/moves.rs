// SPDX-License-Identifier: Apache-2.0
//! The platform's moves that a yes, a no or a duplicate link calls for, and that a held card's pulls call for, each following its line (of the log) once; the move for `begun`, which follows a turn's first claim; and the hand-on that the end of a turn owes, once, and which ends owe it.

mod pulls;

use firstorder_flow_domain::{Begin, Follows, Situation, Step};
use wire::Open;
use wire::access::Kind;
use wire::board::{Grounds, Holder, Role, Via, Why};
use wire::flow::{Ending, Loss, Occasion};

use crate::fixtures::{
    Log, at, claimed, declined, duplicate, ended, into, lost, moved, newer_end, next_step, person,
    platform, pull, sample, session, situation, started, stopping, turn, unlinked,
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

/// The platform's move that a yes, a no or a duplicate link calls for follows its line (of the log) once, where the board offers its code on the card, and a later such line takes its place.
///
/// Scenario: an investigated card in waiting for a yes is accepted; accepted while the board offers its move into landing; declined; accepted while a person holds it; accepted while no one does; accepted, moved by the program into waiting to start, and moved back into intake by a person at noon; accepted and then opened again into intake; accepted while it stands in working. A card in intake that no turn worked is linked as a duplicate by link 1; by links 1 and 2, of which link 1 is then removed, or link 2, or both; and by link 3 once both are removed, while a link of the kind `duplicate` stands on it wherever one was not removed. An investigated card in waiting for a yes is accepted and then declined while a person holds it, and handed back; linked as a duplicate and then accepted; accepted and then linked as a duplicate. Each is asked its step a minute after noon, the board offering the moves that it gives such a card: `accepted` or `declined`, as the card carries a yes or a no, `duplicate` where a link of that kind stands, and `withdrawn`, while the program or no one holds it short of the gate; `pull_opened` alone while a person holds it there; and `signoff_needed` and `handed_on` in working. Last, the run of a card accepted, whose pull of link 1 is then found open, and which then closes, is read.
///
/// Expected behavior:
/// - the accepted card moves into waiting to start, for `accepted`, and into the role that the board offers its move into, where that is another; the declined one into dropped, for `declined`;
/// - each card on which a link of the kind `duplicate` stands moves into dropped, for `duplicate`, whichever link was removed; the card whose links were both removed, on which the board offers no `duplicate`, begins its investigation's first turn, as turn 1 in session 1;
/// - the card accepted, declined and handed back moves for `declined`; the card linked and then accepted moves for `accepted`; the card accepted and then linked moves for `duplicate`: the later line takes the place of the earlier;
/// - the card that a person holds, on which the board offers no `accepted`, waits for no time; the one that no one holds moves for `accepted`;
/// - the card moved back begins the investigation's second turn, for the news of its move; once opened again, the card begins its reopen's turn; the card in working begins a build's first session: none moves for the yes;
/// - that card owes no move, of either kind of line.
#[test]
fn the_platforms_move_follows_its_line_of_the_log_once() {
    let held = |holder, offered| Situation {
        holder: Open::Known(holder),
        offered,
        ..situation(Role::WaitingForYes)
    };
    let accepted = investigated().person(0, sample("card.accepted"));
    let cases: [Case; 6] = [
        (
            "accepted",
            accepted.clone(),
            yes(Role::WaitingForYes),
            moving(Role::WaitingToStart, Why::Accepted),
        ),
        (
            "declined",
            investigated().person(0, sample("card.declined")),
            no(Role::WaitingForYes),
            moving(Role::Dropped, Why::Declined),
        ),
        (
            "held by a person",
            accepted.clone(),
            held(person(), vec![into(Role::Working, Why::PullOpened)]),
            Step::Wait { until: None },
        ),
        (
            "held by no one",
            accepted.clone(),
            held(
                Holder::NoOne,
                vec![
                    into(Role::WaitingToStart, Why::Accepted),
                    into(Role::Dropped, Why::Withdrawn),
                ],
            ),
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
            yes(Role::Intake),
            second(1, Kind::Investigate, Occasion::News),
        ),
        (
            "opened again",
            accepted.clone().person(0, sample("card.reopened")),
            yes(Role::Intake),
            second(1, Kind::Investigate, Occasion::Reopened),
        ),
    ];

    for (name, log, card, expected) in cases
        .into_iter()
        .chain(duplicates())
        .chain(later_lines())
        .chain(as_offered())
    {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
    assert_eq!(
        accepted
            .program(pull("pull.opened", 1))
            .person(0, sample("card.closed"))
            .run()
            .follows,
        Follows::default()
    );
}

/// One case of the platform's moves: its name, its log, its situation, and the step that it expects.
type Case = (&'static str, Log, Situation, Step);

/// Returns the situation of a card short of the gate, in `role`, which the program holds and which carries a yes: the board offers `accepted` and `withdrawn` on it.
fn yes(role: Role) -> Situation {
    Situation {
        offered: vec![
            into(Role::WaitingToStart, Why::Accepted),
            into(Role::Dropped, Why::Withdrawn),
        ],
        ..situation(role)
    }
}

/// Returns the situation of a card short of the gate, in `role`, which the program holds and which carries a no: the board offers `declined` and `withdrawn` on it.
fn no(role: Role) -> Situation {
    Situation {
        offered: vec![
            into(Role::Dropped, Why::Declined),
            into(Role::Dropped, Why::Withdrawn),
        ],
        ..declined(role)
    }
}

/// Returns the situation of a card short of the gate, in `role`, on which a link of the kind `duplicate` stands, which the program holds and which carries a yes: the board offers `accepted`, `duplicate` and `withdrawn` on it.
fn linked(role: Role) -> Situation {
    Situation {
        offered: vec![
            into(Role::WaitingToStart, Why::Accepted),
            into(Role::Dropped, Why::Duplicate),
            into(Role::Dropped, Why::Withdrawn),
        ],
        ..situation(role)
    }
}

/// Returns the cases of duplicate links, on a card in intake that no turn worked: one added; two added, and either or both removed; and one added again once both are removed.
fn duplicates() -> [Case; 5] {
    let one = Log::default().person(0, duplicate(1));
    let two = one.clone().person(0, duplicate(2));
    let neither = two.clone().person(0, unlinked(1)).person(0, unlinked(2));
    let dropped = moving(Role::Dropped, Why::Duplicate);
    [
        ("a duplicate", one, linked(Role::Intake), dropped),
        (
            "two duplicates, the first removed",
            two.clone().person(0, unlinked(1)),
            linked(Role::Intake),
            dropped,
        ),
        (
            "two duplicates, the second removed",
            two.person(0, unlinked(2)),
            linked(Role::Intake),
            dropped,
        ),
        (
            "two duplicates, both removed",
            neither.clone(),
            yes(Role::Intake),
            Step::Begin(Begin {
                turn: turn(1),
                session: session(1),
                kind: Kind::Investigate,
                occasion: Occasion::First,
            }),
        ),
        (
            "linked again",
            neither.person(0, duplicate(3)),
            linked(Role::Intake),
            dropped,
        ),
    ]
}

/// Returns the cases of two lines (of the log) that each call for a move, on an investigated card in waiting for a yes: a yes and then a no while a person holds the card, which is then handed back; a duplicate link and then a yes; a yes and then a duplicate link.
fn later_lines() -> [Case; 3] {
    let accepted = || sample("card.accepted");
    [
        (
            "a yes, then a no, handed back",
            investigated()
                .person(0, sample("card.taken"))
                .person(0, accepted())
                .person(0, sample("card.declined"))
                .person(0, sample("card.handed_back")),
            no(Role::WaitingForYes),
            moving(Role::Dropped, Why::Declined),
        ),
        (
            "a duplicate link, then a yes",
            investigated().person(0, duplicate(1)).person(0, accepted()),
            linked(Role::WaitingForYes),
            moving(Role::WaitingToStart, Why::Accepted),
        ),
        (
            "a yes, then a duplicate link",
            investigated().person(0, accepted()).person(0, duplicate(1)),
            linked(Role::WaitingForYes),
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

/// A turn that ended over its deadline hands its card on to a person once, as a lost one does, and the next such end hands it on again.
///
/// Scenario: a build's first turn ends over its deadline on a card in working; the program hands the card on, and it stands in needs a person; a person comments, and the build's second turn starts and ends over its deadline.
///
/// Expected behavior:
/// - after the first end, the step hands the card on, for turn 1;
/// - once handed on, the card waits for no time;
/// - after the second end, the step hands it on again, for turn 2.
#[test]
fn a_turn_over_its_deadline_hands_its_card_on_as_a_lost_one_does() {
    let over = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(ended(1, 1, Ending::OverDeadline));
    let handed = over.clone().program(sample("card.handed_on"));
    let again = handed
        .clone()
        .person(0, sample("comment.added"))
        .program(started(2, 1, Kind::Build))
        .program(ended(2, 1, Ending::OverDeadline));

    assert_eq!(
        next_step(&over.run(), &situation(Role::Working), at(60)),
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

/// Each end of a turn past which the program's work goes no further hands the turn's card on, once, and no other end does: no such turn is begun again of itself.
///
/// Scenario: a build's first turn ends on a card in working: lost, over its deadline, failed, out of steps, out of money, in a way that a newer program writes, stopped, and completed. Each is asked its step a minute after noon. The first six are asked once more, each once its card is handed on and stands in needs a person.
///
/// Expected behavior:
/// - the first six hand the card on, for turn 1, and once it is handed on they wait for no time;
/// - the card whose turn was stopped begins turn 2 in the same session, for the same occasion;
/// - the card whose turn completed waits for no time.
#[test]
fn each_end_that_a_person_must_take_up_hands_its_card_on_and_no_other_does() {
    let waits = Step::Wait { until: None };
    let over = |end| {
        Log::default()
            .program(started(1, 1, Kind::Build))
            .program(end)
    };

    for (name, end) in [
        ("lost", ended(1, 1, Ending::Lost)),
        ("over its deadline", ended(1, 1, Ending::OverDeadline)),
        ("failed", ended(1, 1, Ending::Failed)),
        ("out of steps", ended(1, 1, Ending::OutOfSteps)),
        ("out of money", ended(1, 1, Ending::OutOfMoney)),
        ("in a way that is not known", newer_end(1, 1, 1)),
    ] {
        let log = over(end);
        let step = next_step(&log.run(), &situation(Role::Working), at(60));
        let handed = log.program(sample("card.handed_on"));
        let then = next_step(&handed.run(), &situation(Role::NeedsPerson), at(60));

        assert_eq!(step, Step::HandOn { turn: turn(1) }, "{name}");
        assert_eq!(then, waits, "{name}, once handed on");
    }
    for (end, expected) in [
        (Ending::Stopped, second(1, Kind::Build, Occasion::First)),
        (Ending::Completed, waits),
    ] {
        let log = over(ended(1, 1, end));

        let step = next_step(&log.run(), &situation(Role::Working), at(60));

        assert_eq!(step, expected, "{end:?}");
    }
}

/// A card waits to start until a pool claims its turn: the move for `begun` follows the turn's first claim, and comes before nothing else.
///
/// Scenario: an investigated card waits to start with a yes, and the board offers `begun` into working on it. Its step is asked with no turn running; once its build's turn 2 starts at noon, offered; once a pool claims the turn's second attempt, which is not the one that runs; once, instead, its first attempt is lost, never started, 5 seconds after noon, and a pool claims the second 10 seconds after noon; and once, instead, a pool claims its first attempt and the program then asks the turn to stop. Each is asked a minute after noon.
///
/// Expected behavior:
/// - with no turn running, the card begins turn 2, a build's first, in session 2, and does not move;
/// - while the turn's offer waits, and after the claim of an attempt that does not run, the card waits for no time;
/// - once a pool claimed the attempt that runs, after a loss or not, the card moves into working, for `begun`;
/// - once the claimed turn is stopping, the card waits until the turn's limit, four hours after noon, and does not move.
#[test]
fn a_card_waits_to_start_until_its_turns_first_claim() {
    let card = Situation {
        offered: vec![into(Role::Working, Why::Begun)],
        ..situation(Role::WaitingToStart)
    };
    let offer = investigated().program(started(2, 2, Kind::Build));
    let other = offer.clone().program(claimed(2, 2));
    let first = offer.clone().program(claimed(2, 1));
    let after_a_loss = offer
        .clone()
        .by(Via::Engine, 5, lost(2, 1, Loss::NeverStarted))
        .by(Via::Engine, 10, claimed(2, 2));
    let asked = first.clone().program(stopping(2, 1));
    let begun = moving(Role::Working, Why::Begun);

    assert_eq!(
        next_step(&investigated().run(), &card, at(60)),
        second(2, Kind::Build, Occasion::First)
    );
    assert_eq!(
        next_step(&offer.run(), &card, at(60)),
        Step::Wait { until: None }
    );
    assert_eq!(
        next_step(&other.run(), &card, at(60)),
        Step::Wait { until: None }
    );
    assert_eq!(next_step(&first.run(), &card, at(60)), begun);
    assert_eq!(next_step(&after_a_loss.run(), &card, at(60)), begun);
    assert_eq!(
        next_step(&asked.run(), &card, at(60)),
        Step::Wait {
            until: Some(at(14_400))
        }
    );
}

/// Returns the cases of an accepted card in working, on which the board offers moves other than the yes's, and of one on which the board offers its move for `accepted` into another role than waiting to start: that move is sent as offered.
fn as_offered() -> [Case; 2] {
    [
        (
            "past the gate",
            investigated().person(0, sample("card.accepted")),
            Situation {
                offered: vec![
                    into(Role::AwaitingSignoff, Why::SignoffNeeded),
                    into(Role::NeedsPerson, Why::HandedOn),
                ],
                ..situation(Role::Working)
            },
            second(2, Kind::Build, Occasion::First),
        ),
        (
            "accepted, offered into the role that the board says",
            investigated().person(0, sample("card.accepted")),
            Situation {
                offered: vec![into(Role::Landing, Why::Accepted)],
                ..situation(Role::WaitingForYes)
            },
            moving(Role::Landing, Why::Accepted),
        ),
    ]
}
