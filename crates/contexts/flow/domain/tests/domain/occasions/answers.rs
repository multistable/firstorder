// SPDX-License-Identifier: Apache-2.0
//! The build that an answered consult owes its card: one, for the answer, which begins once the answering turn has ended and nothing holds the answer; or none, where another build began first, since the start of any build pays it.

use firstorder_flow_domain::{AfterConsult, Judgement, Reason, Situation, Step, judge, start_line};
use wire::access::{Classification, Kind};
use wire::board::{ConsultId, Grounds, Role, Via, Why};
use wire::flow::{Ending, Occasion};
use wire::log::Event;

use super::begin;
use super::consults::built;
use crate::fixtures::{
    Log, at, begun, ended, moved, newer_end, next_step, passed, platform, sample, situation,
    stopping,
};

/// The consult that the build of these tests asked, as the samples number it.
const ASKED: ConsultId = ConsultId::numbered(70);

/// Returns a log in which an investigation ran turn 1 in session 1, and a build turn 2 in session 2, which asked an investigation a question; and the answering turn that followed, turn 3 in session 1, runs, and has handed its answer over.
fn handed_over() -> Log {
    built()
        .program(begun(3, 1, Kind::Investigate, Occasion::Consulted))
        .by(Via::Turn, 0, sample("handover.given"))
}

/// Returns that log with its answering turn ended, as `how` says.
fn answered(how: Ending) -> Log {
    handed_over().program(ended(3, 1, how))
}

/// Returns the situation of a card in `role` on which the answer to the consult numbered `n` is held.
fn held_answer(role: Role, n: u128) -> Situation {
    Situation {
        held_answers: vec![ConsultId::numbered(n)],
        ..situation(role)
    }
}

/// Returns what begins turn 4, a build in session 2, for the answer.
fn goes_on() -> Step {
    begin(4, 2, Kind::Build, Occasion::Answered)
}

/// What happens on a card whose answering turn runs and has handed its answer over.
#[derive(Clone, Copy, Debug)]
enum Act {
    /// The card's engineer passes the held answer on, by a comment of their own, which settles its ask.
    Passes,
    /// The answering turn ends, its work done.
    Ends,
    /// A person says something: the sample line of this kind.
    Says(&'static str),
}

/// Returns each turn that begins on a card, in the situation `card`, whose answering turn runs and has handed its answer over, by its kind and its occasion, as each of `acts` is done, a minute after the one before. After each the card is asked its step twice, half a minute later, when its news has gathered, and a turn that it begins ends at once.
fn begun_by(mut card: Situation, acts: &[Act]) -> Vec<(Kind, Occasion)> {
    let (mut log, mut turns) = (handed_over(), Vec::new());
    for (minute, act) in (1..).zip(acts) {
        let now = minute * 60;
        log = match act {
            Act::Passes => {
                card.held_answers.clear();
                log.person(now, passed())
            }
            Act::Ends => log.by(Via::Engine, now, ended(3, 1, Ending::Completed)),
            Act::Says(kind) => log.person(now, sample(kind)),
        };
        for _ in 0..2 {
            if let Step::Begin(begin) = next_step(&log.run(), &card, at(now + 30)) {
                turns.push((begin.kind, begin.occasion));
                let start = Event::TurnStarted(start_line(&begin, Classification::Public));
                let end = ended(begin.turn.get().get(), 1, Ending::Completed);
                log = log
                    .by(Via::Engine, now + 30, start)
                    .by(Via::Engine, now + 31, end);
            }
        }
    }
    turns
}

/// One answer is one build begun for it at the most, whichever comes first of the engineer's pass, the end of the answering turn and a person's own words; and none is begun for it once another build began since the hand-over.
///
/// Scenario: a card's build asked an investigation a question, whose turn hands its answer over and runs on. The answer is held: the card's engineer passes it on, the answering turn ends, and a person comments, answers an ask or hands the card back, in each of the six orders that these three come in. In two cases more the answer is not held, and a person comments before the turn ends, or after.
///
/// Expected behavior:
/// - no turn begins while the answering turn runs, and none for the answer while it is held;
/// - passed on before the turn ended, or before a person's words, the answer begins one build, at the later of the two; and words that come after that build are news, which begin one more;
/// - where a person's words come first after the turn ended, or before its end while the answer is held, they begin the build, which pays the answer; and the pass that comes after is news too, as a member's comment always is;
/// - an answer that is not held begins its one build as the turn ends, which reads what was said before.
#[test]
fn one_answer_is_one_build_whatever_comes_first() {
    use Act::{Ends, Passes, Says};
    let answer = (Kind::Build, Occasion::Answered);
    let news = (Kind::Build, Occasion::News);

    for words in ["comment.added", "ask.answered", "card.handed_back"] {
        for (acts, turns) in [
            ([Passes, Ends, Says(words)], vec![answer, news]),
            ([Passes, Says(words), Ends], vec![answer]),
            ([Says(words), Passes, Ends], vec![answer]),
            ([Ends, Passes, Says(words)], vec![answer, news]),
            ([Ends, Says(words), Passes], vec![news, news]),
            ([Says(words), Ends, Passes], vec![news, news]),
        ] {
            let held = held_answer(Role::Working, 70);
            assert_eq!(begun_by(held, &acts), turns, "{acts:?}");
        }
    }
    let open = || situation(Role::Working);
    let comments = Says("comment.added");
    assert_eq!(begun_by(open(), &[Ends, comments]), [answer, news]);
    assert_eq!(begun_by(open(), &[comments, Ends]), [answer]);
}

/// A held answer keeps back the build that it owes, and nothing else, until its ask is settled, by a pass or by a withdrawal: the build then begins at once, in the session of the build that asked, and gathers no news first.
///
/// Scenario: a card's build asked an investigation a question, whose turn handed its answer over and ended, at noon. The card is asked its step a minute later: with the answer held, in working, where it needs a person, and in intake; in the same second in which its engineer passes the answer on, and in the one in which the ask is withdrawn; with an answer that was never held; with an older one still held; and, with the answer held or not, while the answering turn runs yet.
///
/// Expected behavior:
/// - held, the card waits for a line (of the log), since its answer is held; in intake, which gives an investigation, since nothing is new;
/// - passed on, withdrawn or never held, and whatever becomes of the older answer, it begins turn 4, a build in session 2, for the answer, though the pass is news that gathers;
/// - while the answering turn runs, it waits, since a turn is going.
#[test]
fn a_held_answer_begins_its_build_once_its_ask_is_settled() {
    let log = || answered(Ending::Completed);
    let waits = |reason| Judgement {
        step: Step::Wait { until: None },
        reason,
    };
    let begins = Judgement {
        step: goes_on(),
        reason: Reason::TurnOwed,
    };
    let (working, intake) = (situation(Role::Working), held_answer(Role::Intake, 70));
    let held = |role| held_answer(role, 70);
    let older = held_answer(Role::Working, 69);

    for (name, log, card, judgement) in [
        (
            "held, in working",
            log(),
            held(Role::Working),
            waits(Reason::AnswerHeld),
        ),
        (
            "held, where it needs a person",
            log(),
            held(Role::NeedsPerson),
            waits(Reason::AnswerHeld),
        ),
        ("held, in intake", log(), intake, waits(Reason::NothingNew)),
        (
            "passed on",
            log().person(60, passed()),
            working.clone(),
            begins,
        ),
        (
            "withdrawn",
            log().person(60, sample("ask.withdrawn")),
            working.clone(),
            begins,
        ),
        ("never held", log(), working.clone(), begins),
        ("an older one held", log(), older, begins),
        (
            "handed over, its turn going",
            handed_over(),
            working,
            waits(Reason::TurnGoing),
        ),
        (
            "held, its turn going",
            handed_over(),
            held(Role::Working),
            waits(Reason::TurnGoing),
        ),
    ] {
        assert_eq!(judge(&log.run(), &card, at(60)), judgement, "{name}");
    }
}

/// The build that asked waits for its held answer where a stop ended it too: letting the card go on does not begin it again, and the settling of the ask does, for the answer and not for what the build had begun for. A person's own words alone begin it meanwhile.
///
/// Scenario: the one build of a card, which began as its first, since an earlier question went unanswered, or since one was answered, asked an investigation a question, and was stopped. The answering turn, in session 2, handed its answer over, which is held, and ended, at noon. The card is asked its step in working, a minute after noon: as it stands, and after a person took a tag off it; after its engineer passed the answer on, and after the ask was withdrawn; and, with the answer held yet, after a person commented, answered an ask or handed the card back at noon.
///
/// Expected behavior:
/// - as it stands, and with the tag off, it waits for a line (of the log), since its answer is held;
/// - once the ask is settled it begins turn 3, a build in session 1, for the answer, and after a person's words the same turn for the news;
/// - it is so whatever the stopped build had begun for.
#[test]
fn a_build_that_a_stop_ended_waits_for_its_held_answer() {
    let waits = Judgement {
        step: Step::Wait { until: None },
        reason: Reason::AnswerHeld,
    };
    let begins = |occasion| Judgement {
        step: begin(3, 1, Kind::Build, occasion),
        reason: Reason::TurnOwed,
    };

    for occasion in [Occasion::First, Occasion::Unanswered, Occasion::Answered] {
        let stopped = || {
            Log::default()
                .program(begun(1, 1, Kind::Build, occasion))
                .by(Via::Turn, 0, sample("consult.asked"))
                .program(stopping(1, 1))
                .program(ended(1, 1, Ending::Stopped))
                .program(begun(2, 2, Kind::Investigate, Occasion::Consulted))
                .by(Via::Turn, 0, sample("handover.given"))
                .program(ended(2, 1, Ending::Completed))
        };
        let held = || held_answer(Role::Working, 70);
        let told = |kind| stopped().person(0, sample(kind));
        let passed_on = stopped().person(0, passed());

        for (name, log, card, judgement) in [
            ("as it stands", stopped(), held(), waits),
            ("a tag taken off", told("tag.removed"), held(), waits),
            (
                "passed on",
                passed_on,
                situation(Role::Working),
                begins(Occasion::Answered),
            ),
            (
                "withdrawn",
                told("ask.withdrawn"),
                situation(Role::Working),
                begins(Occasion::Answered),
            ),
            (
                "a comment",
                told("comment.added"),
                held(),
                begins(Occasion::News),
            ),
            (
                "an answer to an ask",
                told("ask.answered"),
                held(),
                begins(Occasion::News),
            ),
            (
                "handed back",
                told("card.handed_back"),
                held(),
                begins(Occasion::News),
            ),
        ] {
            let judged = judge(&log.run(), &card, at(60));
            assert_eq!(judged, judgement, "{occasion:?}, {name}");
        }
    }
}

/// What is held keeps back no investigation: one that a stop ended is begun again, for the occasion that it had, while an answer to the card's build is held.
///
/// Scenario: a card's answering turn handed its answer over, which is held, and ended. In intake, an investigation began then in session 1 for a person's words, and was stopped. The card is asked its step there a minute after noon.
///
/// Expected behavior:
/// - it begins turn 5, an investigation in session 1, for the news.
#[test]
fn an_investigation_that_a_stop_ended_waits_for_no_held_answer() {
    let log = answered(Ending::Completed)
        .program(begun(4, 1, Kind::Investigate, Occasion::News))
        .program(stopping(4, 1))
        .program(ended(4, 1, Ending::Stopped));

    let step = next_step(&log.run(), &held_answer(Role::Intake, 70), at(60));

    assert_eq!(step, begin(5, 1, Kind::Investigate, Occasion::News));
}

/// An answering turn that handed its answer over hands its card on to nobody, however it ends, and is not owed again where a stop ends it: its consult is settled.
///
/// Scenario: a card's answering turn handed its answer over, and then completed, was lost, ran past its limit, failed, ran out of steps and of money, was stopped, or ended in a way that a newer program wrote. The card is asked its step a minute after noon, in working.
///
/// Expected behavior:
/// - each card begins turn 4, a build in session 2, for the answer.
#[test]
fn an_answering_turn_that_handed_over_hands_no_card_on_and_is_not_owed_again() {
    let ends = [
        Ending::Completed,
        Ending::Lost,
        Ending::OverDeadline,
        Ending::Failed,
        Ending::OutOfSteps,
        Ending::OutOfMoney,
        Ending::Stopped,
    ];
    let newer = handed_over().program(newer_end(3, 1, 2));

    for log in ends.map(answered).into_iter().chain([newer]) {
        let step = next_step(&log.run(), &situation(Role::Working), at(60));
        assert_eq!(step, goes_on(), "{log:?}");
    }
}

/// The answer is owed a build until any build begins, or its card closes, and by no other line; and a build that began for it and was stopped is owed again, for the same occasion.
///
/// Scenario: a card's answering turn handed its answer over and ended. To one such log is added nothing, a person's comment, and the start of an investigation for the news; to another the start of a build, for the answer, for news, for an opening again and for a first turn; and to a third a move into dropped, a move into done by the program, and a close. Last, the build that began for the answer is stopped, and the card handed back, and it is asked its step a minute after noon.
///
/// Expected behavior:
/// - the first three owe the build for the answer to the consult 70;
/// - the next four, and the three closed ones, owe none;
/// - the stopped build begins again, as turn 5 in session 2, for the answer.
#[test]
fn an_answer_is_owed_until_a_build_begins_or_its_card_closes() {
    let over = answered(Ending::Completed);
    let with = |event: Event| over.clone().program(event).run().after_consult;
    let starts = |kind, occasion| begun(4, 2, kind, occasion);

    let owed = [
        over.run().after_consult,
        with(sample("comment.added")),
        with(starts(Kind::Investigate, Occasion::News)),
    ];
    let paid = [
        Occasion::Answered,
        Occasion::News,
        Occasion::Reopened,
        Occasion::First,
    ]
    .map(|occasion| with(starts(Kind::Build, occasion)));
    let closed = [
        with(moved(Role::Working, Role::Dropped, Grounds::Own)),
        with(platform(Role::Landing, Role::Done, Why::LastMerged)),
        with(sample("card.closed")),
    ];
    let stopped = over
        .program(starts(Kind::Build, Occasion::Answered))
        .program(stopping(4, 1))
        .program(ended(4, 1, Ending::Stopped))
        .person(0, sample("card.handed_back"));

    assert_eq!(owed, [Some(AfterConsult::Answered(ASKED)); 3]);
    assert_eq!(paid, [None; 4]);
    assert_eq!(closed, [None; 3]);
    assert_eq!(
        next_step(&stopped.run(), &situation(Role::Working), at(60)),
        begin(5, 2, Kind::Build, Occasion::Answered)
    );
}
