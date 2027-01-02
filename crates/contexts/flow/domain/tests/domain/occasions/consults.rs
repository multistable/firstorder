// SPDX-License-Identifier: Apache-2.0
//! The turns of a consult, by which a build asks an investigation a question: the answering turn, which begins while the consult stands, before every other reason, is not the one that acted last, and leaves what the card owes where it stood; the consult that goes unanswered as that turn ends, or where no pool has a slot for it; and the one build that goes on after. What becomes of a consult that is answered is in `answers`.

use firstorder_flow_domain::{AfterConsult, Begin, Situation, Slots, Step, Turn, start_line};
use wire::Open;
use wire::access::{Classification, Kind};
use wire::board::{ConsultId, Grounds, Role, Via, Why};
use wire::flow::{Ending, Occasion};
use wire::log::Event;

use super::{begin, declined_by_the_platform};
use crate::fixtures::{
    Log, at, begun, declined, ended, held, moved, newer_end, next_step, person, platform, sample,
    session, situation, started, stopping, turn,
};

/// Returns the situation of a card in `role` on which the consult of the samples stands.
fn asked(role: Role) -> Situation {
    Situation {
        consult: Some(ConsultId::numbered(70)),
        ..situation(role)
    }
}

/// Returns a log in which a build runs as turn `n` in session `s`, after `log`, and asks an investigation a question.
fn asking(log: Log, n: u32, s: u32) -> Log {
    log.program(started(n, s, Kind::Build))
        .by(Via::Turn, 0, sample("consult.asked"))
}

/// Returns a log in which an investigation ran its first turn in session 1, and a build its second in session 2, which asked an investigation a question.
pub(super) fn built() -> Log {
    let investigated = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed));
    asking(investigated, 2, 2).program(ended(2, 1, Ending::Completed))
}

/// Returns that log with the answering turn that followed, turn 3 in session 1, ended as `how` says.
fn answered(how: Ending) -> Log {
    built()
        .program(begun(3, 1, Kind::Investigate, Occasion::Consulted))
        .program(ended(3, 1, how))
}

/// A consult that stands on an open card that the program holds begins an investigation once no turn runs, before every other reason and whatever kind the card's role gives, in that kind's session or in a new one.
///
/// Scenario: a card was looked at in session 1 and built in session 2, and its build asked an investigation a question. It is asked its step in working; in working after a person's comment; where it awaits a sign-off, and where it needs a person; while a person holds it, and while a hold of turns stands; and where the answering turn was stopped, and the card handed back. Of two more cards a build alone ran, in session 1, which asked: on one it ended at a stop, and on the other it goes on. Each is asked a minute after noon.
///
/// Expected behavior:
/// - each card that the program holds, with no hold on it, begins an investigation for the consult as its next turn, in session 1: as turn 3, and as turn 4 after the stopped one;
/// - the card that a stop ended the build of begins it in session 2, since no investigation ran, and before the build again;
/// - the taken card, the held one and the one whose build goes on wait for a line (of the log).
#[test]
fn a_standing_consult_begins_an_investigation_before_every_other_reason() {
    let wait = Step::Wait { until: None };
    let answers = |n, s| begin(n, s, Kind::Investigate, Occasion::Consulted);
    let taken = Situation {
        holder: Open::Known(person()),
        ..asked(Role::Working)
    };
    let alone = asking(Log::default(), 1, 1);
    let stopped = alone
        .clone()
        .program(stopping(1, 1))
        .program(ended(1, 1, Ending::Stopped));
    let back = answered(Ending::Stopped).person(0, sample("card.handed_back"));
    let heard = built().person(5, sample("comment.added"));

    for (name, log, card, expected) in [
        ("in working", built(), asked(Role::Working), answers(3, 1)),
        (
            "after a comment",
            heard,
            asked(Role::Working),
            answers(3, 1),
        ),
        (
            "awaiting its sign-off",
            built(),
            asked(Role::AwaitingSignoff),
            answers(3, 1),
        ),
        (
            "needing a person",
            built(),
            asked(Role::NeedsPerson),
            answers(3, 1),
        ),
        ("taken", built(), taken, wait),
        ("held", built(), held(asked(Role::Working)), wait),
        ("handed back", back, asked(Role::Working), answers(4, 1)),
        (
            "its build stopped",
            stopped,
            asked(Role::Working),
            answers(2, 2),
        ),
        ("its build going on", alone, asked(Role::Working), wait),
    ] {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
}

/// An answering turn is not the turn that acted last: what the card owes after it is of the kind, and in the session, of the turn before it.
///
/// Scenario: a card was looked at in session 1 and built in session 2; the build asked an investigation a question, whose turn 3 ended in session 1, and the consult went unanswered. It needs a person, and carries its yes; and instead, a person declined it, and it is dropped. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - the card that needs a person begins a build, as turn 4 in session 2, since a build acted last;
/// - the dropped card tells its decline as turn 4 in session 2, a build's, for the same reason.
#[test]
fn an_answering_turn_is_not_the_one_that_acted_last() {
    let log = answered(Ending::Completed).program(sample("consult.unanswered"));
    let no = log
        .clone()
        .person(0, sample("card.declined"))
        .program(declined_by_the_platform());

    assert_eq!(
        next_step(&log.run(), &situation(Role::NeedsPerson), at(60)),
        begin(4, 2, Kind::Build, Occasion::Unanswered)
    );
    assert_eq!(
        next_step(&no.run(), &declined(Role::Dropped), at(60)),
        begin(4, 2, Kind::Build, Occasion::Declined)
    );
}

/// An answering turn leaves what its card owes where it stood: what a person said before it began is news after it, and a card that no investigation looked at still owes its first, in the session that the answering turn opened.
///
/// Scenario: a card was looked at in session 1 and built in session 2, and another was built alone, in session 1; the build of each asked an investigation a question, and ended. A person then moves each card back into intake, and comments. The answering turn begins after both lines, in session 1 and in session 2, and ends, once naming no line that it read, and once naming the line of its own start; and the consult goes unanswered. Each card is asked its step in intake a minute after noon, and once more when the turn that it begins has ended.
///
/// Expected behavior:
/// - the card that was looked at begins an investigation for the news, as turn 4 in session 1;
/// - the card that was built alone begins its first investigation, as turn 3 in session 2;
/// - each then waits for a line (of the log): no turn is owed twice for the same words.
#[test]
fn what_a_card_owes_before_an_answering_turn_it_owes_after_it() {
    let alone = asking(Log::default(), 1, 1).program(ended(1, 1, Ending::Completed));
    let cases = [
        (built(), 3, 1, 8, Occasion::News),
        (alone, 2, 2, 6, Occasion::First),
    ];

    for (log, n, s, start, occasion) in cases {
        let log = log
            .person(5, moved(Role::Working, Role::Intake, Grounds::Own))
            .person(6, sample("comment.added"))
            .program(begun(n, s, Kind::Investigate, Occasion::Consulted));
        for end in [ended(n, 1, Ending::Completed), newer_end(n, 1, start)] {
            let over = log.clone().program(end);
            let log = over.program(sample("consult.unanswered"));
            let looked_at = log
                .clone()
                .program(begun(n + 1, s, Kind::Investigate, occasion))
                .program(ended(n + 1, 1, Ending::Completed));

            let steps =
                [log, looked_at].map(|log| next_step(&log.run(), &situation(Role::Intake), at(60)));

            let investigates = begin(n + 1, s, Kind::Investigate, occasion);
            assert_eq!(steps, [investigates, Step::Wait { until: None }]);
        }
    }
}

/// The build that a consult owes once it went unanswered stands apart from a decline to tell and from an opening again: none of the three takes another's place, whichever line (of the log) comes first.
///
/// Scenario: a card was looked at in session 1 and built in session 2, and its answering turn, turn 3, ended. A person declines one such card before its consult goes unanswered, and another after, and the program then moves each into dropped. Two more are opened again, one before the consult goes unanswered and one after. Each is asked its step a minute after noon, in dropped or in working, and once more when the turn that it begins has ended.
///
/// Expected behavior:
/// - each declined card begins turn 4 in session 2, to tell its decline, and then retires its run: it is told once, and no build goes on;
/// - each card that was opened again begins turn 4 in session 2, a build, for the opening, and then waits for a line: that one build pays the consult too.
#[test]
fn a_decline_an_opening_again_and_a_consults_build_take_no_place_of_each_other() {
    let unanswered = || sample("consult.unanswered");
    let both_ways = |line: Event| {
        let over = answered(Ending::Completed);
        [
            over.clone().person(0, line.clone()).program(unanswered()),
            over.program(unanswered()).person(0, line),
        ]
    };
    let dropped = (Occasion::Declined, declined(Role::Dropped), Step::Retire);
    let working = (
        Occasion::Reopened,
        situation(Role::Working),
        Step::Wait { until: None },
    );
    let declines = both_ways(sample("card.declined"))
        .map(|log| (log.program(declined_by_the_platform()), &dropped));
    let openings = both_ways(sample("card.reopened")).map(|log| (log, &working));

    for (log, (occasion, card, after)) in declines.into_iter().chain(openings) {
        let paid = log
            .clone()
            .program(begun(4, 2, Kind::Build, *occasion))
            .program(ended(4, 1, Ending::Completed));

        assert_eq!(
            next_step(&log.run(), card, at(60)),
            begin(4, 2, Kind::Build, *occasion),
            "{log:?}"
        );
        assert_eq!(next_step(&paid.run(), card, at(60)), *after, "{log:?}");
    }
}

/// A card that was closed owes its consult's build no more, though it is opened by a move.
///
/// Scenario: a built card's answering turn ended and its consult went unanswered. A person moves one such card into dropped, the program moves another into done once its last pull is merged, and a person closes a third; and a fourth goes on. A person then moves the first back into working, and it is asked its step a minute after noon.
///
/// Expected behavior:
/// - the card that goes on owes the build, and none of the closed ones does;
/// - the card that was moved back begins a build for the news of its move, as turn 4 in session 2, and not for the consult.
#[test]
fn a_card_that_was_closed_owes_its_consults_build_no_more() {
    let open = answered(Ending::Completed).program(sample("consult.unanswered"));
    let withdrawn = open
        .clone()
        .person(0, moved(Role::Working, Role::Dropped, Grounds::Own));
    let closed = [
        withdrawn.clone(),
        open.clone()
            .program(platform(Role::Landing, Role::Done, Why::LastMerged)),
        open.clone().person(0, sample("card.closed")),
    ];
    let back = withdrawn.person(0, moved(Role::Dropped, Role::Working, Grounds::Own));

    assert_eq!(open.run().after_consult, Some(AfterConsult::Unanswered));
    assert_eq!(closed.map(|log| log.run().after_consult), [None; 3]);
    assert_eq!(
        next_step(&back.run(), &situation(Role::Working), at(60)),
        begin(4, 2, Kind::Build, Occasion::News)
    );
}

/// Once its answering turn ended, in any way but by a stop, a consult that stands still goes unanswered, whoever holds the card; and no such end hands the card on.
///
/// Scenario: a card's answering turn completed, was lost, ran past its limit, failed, and ran out of steps and of money, and ended in a way that a newer program wrote; and it was stopped. The card is asked its step while its consult stands, the one that failed while a person holds it too, and then, with the consult unanswered, a minute after noon.
///
/// Expected behavior:
/// - each card but the stopped one says that its consult went unanswered, the taken one too, and then begins the build that goes on, as turn 4, and hands nothing on;
/// - the stopped one begins an investigation for the consult again.
#[test]
fn a_consult_whose_answering_turn_ended_goes_unanswered_and_hands_no_card_on() {
    let unanswered = Step::Unanswered {
        consult: ConsultId::numbered(70),
    };
    let newer = built()
        .program(begun(3, 1, Kind::Investigate, Occasion::Consulted))
        .program(newer_end(3, 1, 2));
    let ends = [
        Ending::Completed,
        Ending::Lost,
        Ending::OverDeadline,
        Ending::Failed,
        Ending::OutOfSteps,
        Ending::OutOfMoney,
    ];

    for log in ends.map(answered).into_iter().chain([newer]) {
        let told = log.clone().program(sample("consult.unanswered"));

        let step = next_step(&log.run(), &asked(Role::Working), at(60));
        assert_eq!(step, unanswered, "{log:?}");
        let after = next_step(&told.run(), &situation(Role::Working), at(60));
        let goes_on = begin(4, 2, Kind::Build, Occasion::Unanswered);
        assert_eq!(after, goes_on, "{log:?}");
    }
    let taken = Situation {
        holder: Open::Known(person()),
        ..asked(Role::Working)
    };
    let failed = answered(Ending::Failed).run();
    assert_eq!(next_step(&failed, &taken, at(60)), unanswered);
    let stopped = answered(Ending::Stopped).run();
    assert_eq!(
        next_step(&stopped, &asked(Role::Working), at(60)),
        begin(4, 1, Kind::Investigate, Occasion::Consulted)
    );
}

/// A build that asked and then ended in a way that owes its card's hand-on is handed on first, and its consult stands all the same: the investigation begins, and then the one build, though the card needs a person by then.
///
/// Scenario: a card's first turn, a build in session 1, asks an investigation a question and fails. The card is asked its step a minute after noon in working; then, handed on, where it needs a person; and there again once its answering turn, turn 2 in session 2, ended, and the consult went unanswered.
///
/// Expected behavior:
/// - it hands the card on for turn 1;
/// - then it begins turn 2, an investigation in session 2, for the consult;
/// - last it begins turn 3, a build in session 1, since the consult went unanswered.
#[test]
fn a_failed_build_that_asked_is_handed_on_and_its_consult_stands() {
    let failed = asking(Log::default(), 1, 1).program(ended(1, 1, Ending::Failed));
    let handed = failed.clone().program(sample("card.handed_on"));
    let settled = handed
        .clone()
        .program(begun(2, 2, Kind::Investigate, Occasion::Consulted))
        .program(ended(2, 1, Ending::Completed))
        .program(sample("consult.unanswered"));

    let steps = [
        next_step(&failed.run(), &asked(Role::Working), at(60)),
        next_step(&handed.run(), &asked(Role::NeedsPerson), at(60)),
        next_step(&settled.run(), &situation(Role::NeedsPerson), at(60)),
    ];

    assert_eq!(
        steps,
        [
            Step::HandOn { turn: turn(1) },
            begin(2, 2, Kind::Investigate, Occasion::Consulted),
            begin(3, 1, Kind::Build, Occasion::Unanswered),
        ]
    );
}

/// Where the pool that the card's offers go to has no slot for an investigation, the one that a consult asks for begins nowhere, and no other turn is held back so; and the build that goes on once the consult went unanswered waits for a role of the card that gives a build.
///
/// Scenario: a turn for each occasion is an investigation's, and is asked of a pool with two slots of a build and none of an investigation, and of one with a slot of an investigation alone. A card was looked at in session 1 and built in session 2, and its build asked an investigation a question; a person moved the card back into intake, and the consult went unanswered with no turn between. The card is asked its step a minute after noon: in intake; there again, once the turn that it begins has ended; and then in working.
///
/// Expected behavior:
/// - the consult's alone finds no slot, in the first pool alone;
/// - in intake the card begins an investigation for the news of its move, as turn 3 in session 1, and then waits for a line (of the log); and in working it begins the build, as turn 4 in session 2.
#[test]
fn a_consults_investigation_alone_begins_nowhere_for_want_of_a_slot() {
    let none = Slots {
        build: 2,
        investigate: 0,
    };
    let one = Slots {
        build: 0,
        investigate: 1,
    };
    for (occasion, finds_none) in [
        (Occasion::First, false),
        (Occasion::Declined, false),
        (Occasion::Reopened, false),
        (Occasion::News, false),
        (Occasion::Consulted, true),
        (Occasion::Unanswered, false),
        (Occasion::Answered, false),
    ] {
        let begin = Begin {
            turn: turn(1),
            session: session(1),
            kind: Kind::Investigate,
            occasion,
        };

        assert_eq!(begin.finds_no_slot(none), finds_none, "{occasion:?}");
        assert!(!begin.finds_no_slot(one), "{occasion:?}");
    }

    let moved_back = built()
        .person(5, moved(Role::Working, Role::Intake, Grounds::Own))
        .program(sample("consult.unanswered"));
    let looked_at = moved_back
        .clone()
        .program(begun(3, 1, Kind::Investigate, Occasion::News))
        .program(ended(3, 1, Ending::Completed))
        .run();
    let (intake, working) = (situation(Role::Intake), situation(Role::Working));
    assert_eq!(
        [
            next_step(&moved_back.run(), &intake, at(60)),
            next_step(&looked_at, &intake, at(60)),
            next_step(&looked_at, &working, at(60)),
        ],
        [
            begin(3, 1, Kind::Investigate, Occasion::News),
            Step::Wait { until: None },
            begin(4, 2, Kind::Build, Occasion::Unanswered),
        ]
    );
}

/// Returns `log` with a person's comment.
fn commented(log: Log) -> Log {
    log.person(5, sample("comment.added"))
}

/// Returns `log` with the turn that runs, if one does, stopped since a person took the card, and with the card handed back.
fn taken_and_back(log: Log) -> Log {
    let stopped = match log.run().turn {
        Turn::Running(running) => {
            let n = running.turn.get().get();
            log.program(stopping(n, 1))
                .program(ended(n, 1, Ending::Stopped))
        }
        Turn::Settled(_) => log,
    };
    stopped.person(5, sample("card.handed_back"))
}

/// Returns each turn that the program begins on a card in working whose build asked an investigation a question, and whose log is `log`, by its kind and its occasion, where each turn does its work, and none settles the consult: `act` is what a person does, after `n` of the lines that the program writes. No more than twenty lines are written.
fn begun_with(mut log: Log, n: usize, act: fn(Log) -> Log) -> Vec<(Kind, Occasion)> {
    let mut card = asked(Role::Working);
    let (mut turns, mut written) = (Vec::new(), 0);
    while written < 20 {
        if written == n {
            log = act(log);
        }
        let run = log.run();
        let line = match next_step(&run, &card, at(60)) {
            Step::Begin(begin) => {
                turns.push((begin.kind, begin.occasion));
                Event::TurnStarted(start_line(&begin, Classification::Public))
            }
            Step::Unanswered { consult: _ } => {
                card.consult = None;
                sample("consult.unanswered")
            }
            Step::Wait { until: _ } => match run.turn {
                Turn::Running(running) => ended(running.turn.get().get(), 1, Ending::Completed),
                Turn::Settled(_) => break,
            },
            step @ (Step::End {
                turn: _,
                attempt: _,
            }
            | Step::Stop {
                turn: _,
                attempt: _,
                cause: _,
            }
            | Step::HandOn { turn: _ }
            | Step::Move { to: _, why: _ }
            | Step::Retire) => panic!("a step that no such card takes: {step:?}"),
        };
        log = log.program(line);
        written += 1;
    }
    turns
}

/// One consult is one build begun again, never two, whichever of a person's comment, the end of the answering turn and a person's taking of the card comes first.
///
/// Scenario: a card's build asked an investigation a question, and ended. The program then writes the start of the answering turn, its end, that the consult went unanswered, the start of the build that goes on, and its end. A person comments before the first of these, and, in other runs, after each of the first four; and in five more runs a person takes the card at the same place, which stops the turn that runs, and hands it back. In one more, they take it while the build that asked runs still, and hand it back.
///
/// Expected behavior:
/// - with a comment that comes before the build started, the answering turn and that one build alone begin; one that comes while the build runs is news past it, and begins one more, for news;
/// - taken while the answering turn runs, the card has that turn again and then the one build; taken while the build runs, it has the build again, for its own occasion; and else, taken before the build that asked had ended too, the answering turn and that one build alone.
#[test]
fn one_consult_is_one_build_begun_again_whatever_comes_first() {
    let answers = (Kind::Investigate, Occasion::Consulted);
    let goes_on = (Kind::Build, Occasion::Unanswered);
    let news = (Kind::Build, Occasion::News);
    let once = vec![answers, goes_on];

    let heard: Vec<_> = (0..5).map(|n| begun_with(built(), n, commented)).collect();
    let taken: Vec<_> = (0..5)
        .map(|n| begun_with(built(), n, taken_and_back))
        .collect();
    let asking_still = asking(Log::default(), 1, 1);
    let while_it_asks = begun_with(asking_still, 0, taken_and_back);

    assert_eq!(heard[..4], vec![once.clone(); 4]);
    assert_eq!(heard[4], [answers, goes_on, news]);
    assert_eq!(while_it_asks, once);
    assert_eq!(
        taken,
        [
            once.clone(),
            vec![answers, answers, goes_on],
            once.clone(),
            once,
            vec![answers, goes_on, goes_on],
        ]
    );
}
