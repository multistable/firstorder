// SPDX-License-Identifier: Apache-2.0
//! Since when a card waits, where its line (of the log) is not the one that its state (of a card) alone gives, at which station it is while an agent has it, and which of several states that hold is told.

use firstorder_flow_domain::{Attempt, Gate, KeptAttempt};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{Grounds, PlatformCommand, Role, Via, Why as Code};
use wire::flow::{Ending, Loss, Occasion, Since, StateCode, Station, WaitsOn};
use wire::log::Event;

use super::asks::withdrawn;
use super::{
    CONSULT, Card, NOW, answer_held, answering, asked, building, going, heard, line, new, offered,
    over, time, took,
};
use crate::fixtures::{
    Log, at, begun, declined, ended, into, kept, lost, moved, passed, platform, pull, sample,
    stopping,
};

/// Returns a card in `role` with the log `log`, on which the board offers `offer`.
fn offering(log: Log, role: Role, offer: PlatformCommand) -> Card {
    let mut card = Card::new(log, role);
    card.situation.offered = vec![offer];
    card
}

/// Returns what is told of `card` at `now`, its code and since when.
fn told(card: &Card, now: u32) -> (StateCode, Since) {
    let why = card.why_at(now).unwrap();
    (why.state.code(), why.since)
}

/// Returns the cards whose next step is owed or whose turn begins, each with when it is asked about and what it is told.
fn owed() -> Vec<(Card, u32, (StateCode, Since))> {
    let done = |how| over(Kind::Investigate, how);
    let yes = into(Role::WaitingToStart, Code::Accepted);
    let accepted = done(Ending::Completed).person(70, sample("card.accepted"));
    let opened = accepted.clone().by(Via::Engine, 75, pull("pull.opened", 1));
    let begun = into(Role::Working, Code::Begun);
    let mut past = Card::new(building(), Role::Working).keeping(heard(NOW));
    past.unlogged.leased_until = Some(at(20_000));
    let again = done(Ending::Completed)
        .person(70, sample("card.closed"))
        .person(80, sample("card.reopened"));
    let comments = done(Ending::Completed)
        .person(60, sample("comment.added"))
        .person(65, sample("comment.added"));
    let step = StateCode::NextStepOwed;
    let yes_in_place =
        |log: Log, s| Card::new(log.person(s, sample("card.accepted")), Role::Working);
    let works = || new().person(50, moved(Role::Intake, Role::Working, Grounds::Own));
    let mut ungated = yes_in_place(works(), 70);
    ungated.situation.gate = Gate::Ungated;
    vec![
        (past, 14_440, (step, time(14_440))),
        (
            yes_in_place(works(), 70),
            NOW,
            (StateCode::Calling, line(70, 3)),
        ),
        (
            yes_in_place(again.clone(), 90),
            NOW,
            (StateCode::Calling, line(90, 6)),
        ),
        (ungated, NOW, (StateCode::Calling, line(50, 2))),
        (
            offering(accepted, Role::Intake, yes),
            NOW,
            (step, line(70, 4)),
        ),
        (
            offering(opened, Role::Working, into(Role::Landing, Code::PullOpened)),
            NOW,
            (step, line(75, 5)),
        ),
        (
            offering(building(), Role::WaitingToStart, begun).keeping(heard(NOW)),
            NOW,
            (step, line(40, 3)),
        ),
        (
            Card::new(done(Ending::Stopped), Role::Intake),
            NOW,
            (StateCode::Calling, line(30, 3)),
        ),
        (
            Card::new(again, Role::Intake),
            NOW,
            (StateCode::Calling, line(80, 5)),
        ),
        (
            Card::new(comments, Role::Intake),
            NOW,
            (StateCode::Calling, line(60, 4)),
        ),
    ]
}

/// Returns the cards on which a build asked an investigation a question, each with what it is told an hour after noon.
fn consulted() -> Vec<(Card, (StateCode, Since))> {
    let asked = going(Kind::Build)
        .by(Via::Turn, 25, sample("consult.asked"))
        .by(Via::Engine, 30, ended(1, 1, Ending::Completed));
    let answered = asked
        .clone()
        .by(
            Via::Engine,
            40,
            begun(2, 2, Kind::Investigate, Occasion::Consulted),
        )
        .by(Via::Engine, 50, ended(2, 1, Ending::Completed));
    let settled = answered
        .clone()
        .by(Via::Engine, 51, sample("consult.unanswered"));
    let standing = |log| {
        let mut card = Card::new(log, Role::Working);
        card.situation.consult = Some(CONSULT);
        card
    };
    let mut no_slot = standing(asked.clone());
    no_slot.unlogged.pool.as_mut().unwrap().slots.investigate = 0;
    vec![
        (standing(asked), (StateCode::Calling, line(30, 4))),
        (no_slot, (StateCode::NextStepOwed, line(30, 4))),
        (standing(answered), (StateCode::NextStepOwed, line(50, 6))),
        (
            Card::new(settled, Role::Working),
            (StateCode::Calling, line(51, 7)),
        ),
    ]
}

/// Returns the cards whose answering turn handed its answer over 45 seconds after noon, each with what it is told an hour after noon: the answer is held by the ask 28, of its comment's id, or was never held.
fn answered() -> Vec<(Card, (StateCode, Since))> {
    let answers = answering(Ending::Completed);
    let held = answers.clone().by(Via::Turn, 45, asked(28));
    let over = |log: Log, then: Option<(u32, Event)>| {
        let log = log.by(Via::Turn, 45, sample("handover.given"));
        let log = then
            .into_iter()
            .fold(log, |log, (s, event)| log.person(s, event));
        log.by(Via::Engine, 50, ended(2, 1, Ending::Completed))
    };
    let comments = || sample("comment.added");
    let ended = || answer_held(Ending::Completed).log;
    let mut by_a_comment = answer_held(Ending::Stopped);
    by_a_comment.log = by_a_comment.log.person(60, comments());
    let goes_on = |log, s, seq| {
        let card = Card::new(log, Role::Working);
        (card, (StateCode::Calling, line(s, seq)))
    };
    let waits = (StateCode::AnswerHeld, line(50, 7));
    let stopped = answer_held(Ending::Stopped);
    vec![
        (answer_held(Ending::Completed), waits),
        (stopped.clone(), waits),
        (by_a_comment, (StateCode::Calling, line(60, 8))),
        goes_on(stopped.log.person(60, passed()), 60, 8),
        goes_on(ended().person(60, comments()).person(65, passed()), 60, 8),
        goes_on(ended().person(60, passed()), 60, 8),
        goes_on(ended().person(60, passed()).person(65, passed()), 60, 8),
        goes_on(ended().person(60, withdrawn(28)), 60, 8),
        goes_on(ended().person(60, withdrawn(21)), 50, 7),
        goes_on(over(held.clone(), Some((47, passed()))), 50, 8),
        goes_on(over(answers, None).person(60, withdrawn(28)), 50, 6),
    ]
}

/// Returns the cards whose turn runs, or that wait for a person, each with what it is told an hour after noon.
fn waiting() -> Vec<(Card, (StateCode, Since))> {
    let working = |log| Card::new(log, Role::Working);
    let leaving = |stopped| KeptAttempt {
        stopped,
        ..KeptAttempt {
            is: Attempt::Leaving,
            ..heard(2_000)
        }
    };
    let asked_to_stop = building().by(Via::Engine, 70, stopping(1, 1));
    let closing = going(Kind::Build).person(70, sample("card.closed"));
    let mut alone = working(going(Kind::Build)).keeping(offered());
    alone.unlogged.offered = Some(at(20));
    alone.unlogged.pool.as_mut().unwrap().heard = None;
    let second = KeptAttempt {
        heard: Some(at(60)),
        ..kept(1, 2, Attempt::Claimed)
    };
    let next = building().by(Via::Engine, 50, lost(1, 1, Loss::Crashed));
    let mut never = working(over(Kind::Build, Ending::Completed));
    never.unlogged.leased_until = None;
    let looked_at = over(Kind::Investigate, Ending::Completed);
    let ended_late =
        over(Kind::Build, Ending::OverDeadline).by(Via::Engine, 31, sample("card.handed_on"));
    let stops = StateCode::Stopping;
    vec![
        (
            working(asked_to_stop).keeping(leaving(Some(at(70)))),
            (stops, line(70, 4)),
        ),
        (
            working(building()).keeping(leaving(Some(at(70)))),
            (stops, time(70)),
        ),
        (
            working(building()).keeping(leaving(None)),
            (StateCode::GoneQuiet, time(2_000)),
        ),
        (
            Card::new(closing, Role::Done).keeping(offered()),
            (stops, line(70, 3)),
        ),
        (
            working(took(building())).taken().keeping(heard(NOW)),
            (stops, line(70, 4)),
        ),
        (
            working(ended_late).keeping(heard(NOW - 900)),
            (StateCode::HandedOn, line(31, 4)),
        ),
        (alone, (StateCode::Offline, time(20))),
        (
            working(going(Kind::Build)).keeping(heard(NOW - 50)),
            (StateCode::AtWork, time(NOW - 50)),
        ),
        (
            working(next).keeping(KeptAttempt {
                heard: Some(at(NOW - 40)),
                ..second
            }),
            (StateCode::AtWork, time(NOW - 40)),
        ),
        (never, (StateCode::StoodStill, line(10, 1))),
        (
            Card::new(looked_at, Role::Intake).undecided(),
            (StateCode::AwaitsYes, line(10, 1)),
        ),
        (
            Card::new(new(), Role::Intake).taken(),
            (StateCode::Taken, line(10, 1)),
        ),
    ]
}

/// Since when a card waits is the line (of the log) that makes it so, the nearest one, or a time that the program alone keeps where no line says it.
///
/// Scenario: an hour after noon, but for the first. Steps owed: a build claimed at 40 seconds past its limit, asked about as it reaches it; an accepted card; one accepted before its pull opened; a claimed card that waits to start; an investigation that a stop ended; a card opened again; a card with two comments; and, accepted where it stands in working, with no move after, a card that was moved there with no yes, one that was opened again there, and one whose type asks no yes. A build that asked an investigation a question: its consult stands, where the pool has a slot for one and where it has none; the turn that answers it ended; and it went unanswered. One whose question was answered: the answer is held, where the build did its work, where a stop ended it, and where a person then commented on the card of the stopped one; was passed on, after a stopped build, after a person's comment, once and a second time after; was let go as its ask was withdrawn, and was not as another was; was passed on before its turn ended; and was never held, though an ask of its comment's id is said to be withdrawn. Turns that run: one asked to stop, one that the store alone knows to be stopped, one whose claim lapsed and is known to have; one that ended at its limit, whose attempt was heard of no more; one offered on a card that was closed, and one claimed on a card that a person took; one offered to a pool with no runner (of a pool); a claim that the log does not have yet, of a first attempt and of a second after the first was claimed and lost. Persons': a card asked about where no engine ever had the lease (of the engine); one that was looked at, carries no yes and never moved; and one that its creator took as they created it.
///
/// Expected behavior:
/// - each is told since the line, or the time, that is written beside it;
/// - a time that no line says comes with no line;
/// - what came with the card's creation is since its first line;
/// - the turn of a card that was accepted where it stands is owed since that yes, and where its type asks none, since the move before it;
/// - an answer that is held is told since its turn ended, and the build that it owes since the first line that settled its ask, or since the person's comment before that, which owes the same build.
#[test]
fn since_when_is_the_nearest_line_that_makes_it_so() {
    for (card, now, expected) in owed() {
        assert_eq!(told(&card, now), expected);
    }
    for (card, expected) in waiting().into_iter().chain(consulted()).chain(answered()) {
        assert_eq!(told(&card, NOW), expected);
    }
}

/// A card that a person holds, whose sign-off is open and that a last merge still owes its end, is told as waiting for that sign-off, and for what comes after, where it is open still. Any other is told as taken.
///
/// Scenario: a person took a card in working 70 seconds after noon, whose pull is found open at 75, and merged at 80, and who moved it into awaiting sign-off at 90; its sign-off is open. It is asked about in both roles, and where the board offers the move for `last_merged`; so is a card whose pull merged at 65, before they took it; one whose pull is found open alone; the first again in a role that a newer program wrote; and the first with no open sign-off.
///
/// Expected behavior:
/// - in working and in awaiting sign-off, it waits for a sign-off, on an engineer, since the merge, at the station of its column, in the sentence that this test writes out;
/// - offered its end, its next step is owed, since the merge;
/// - the card that was taken after its merge waits for its sign-off since it was taken;
/// - the card whose pull is open, the one in a role that the program does not know and the one whose sign-off is not open are taken, since they were.
#[test]
fn a_held_card_that_merged_is_told_to_wait_for_its_sign_off() {
    let found = |log: Log, s, kind| log.by(Via::Engine, s, pull(kind, 1));
    let opened = || found(took(new()), 75, "pull.opened");
    let merged = || found(opened(), 80, "pull.merged");
    let moves = moved(Role::Working, Role::AwaitingSignoff, Grounds::Own);
    let held = |log, role| {
        let mut card = Card::new(log, role).taken();
        card.situation.signoff_open = true;
        card
    };
    let first = || held(merged(), Role::Working);
    let stands = [
        first(),
        held(merged().person(90, moves), Role::AwaitingSignoff),
    ]
    .map(|card| {
        let why = card.why().unwrap();
        let (code, whom) = (why.state.code(), why.state.waits_on());
        (code, why.state.says(), whom, why.station, why.since)
    });
    let before = took(found(found(new(), 60, "pull.opened"), 65, "pull.merged"));
    let mut ends = first();
    ends.situation.offered = vec![into(Role::Done, Code::LastMerged)];
    let mut newer = first();
    newer.situation.role = Open::Unknown(json!("newer"));
    let mut signed = first();
    signed.situation.signoff_open = false;

    let says = "The card's work has merged, and the card waits for a person's sign-off. An engineer signs it off, and the program then closes it.";
    let waits = |station| {
        let whom = Some(WaitsOn::Engineer);
        let code = StateCode::AwaitsSignoff;
        (code, says.to_owned(), whom, Some(station), line(80, 4))
    };
    assert_eq!(stands, [waits(Station::Build), waits(Station::Verify)]);
    let others = [
        ends,
        held(before, Role::Working),
        held(opened(), Role::Working),
        newer,
        signed,
    ];
    assert_eq!(
        others.map(|card| told(&card, NOW)),
        [
            (StateCode::NextStepOwed, line(80, 4)),
            (StateCode::AwaitsSignoff, line(70, 4)),
            (StateCode::Taken, line(70, 2)),
            (StateCode::Taken, line(70, 2)),
            (StateCode::Taken, line(70, 2)),
        ]
    );
}

/// A closed card is told as closed whatever the program does; a program that stands still is told before one that is late, and both before whatever the card waits for.
///
/// Scenario: a closed card, and one that a person took, where no engine has the lease (of the engine) and the program fails at the card; and the taken one once an engine has the lease again.
///
/// Expected behavior:
/// - the closed one is closed; the taken one stands still, since the lease ran out, and is then late, since the program began to fail at it.
#[test]
fn a_closed_card_comes_first_then_a_program_that_stands_still_then_one_that_is_late() {
    let failing = |mut card: Card, until| {
        card.unlogged.failing_since = Some(at(3_000));
        card.unlogged.leased_until = Some(at(until));
        card
    };
    let closed = over(Kind::Build, Ending::Completed).person(70, sample("card.closed"));
    let taken = Card::new(took(new()), Role::Intake).taken();

    let closed = failing(Card::new(closed, Role::Done), NOW);
    assert_eq!(told(&closed, NOW), (StateCode::Closed, line(70, 4)));
    let still = failing(taken.clone(), NOW);
    assert_eq!(told(&still, NOW), (StateCode::StoodStill, time(NOW)));
    let late = failing(taken, NOW + 1);
    assert_eq!(told(&late, NOW), (StateCode::Late, time(3_000)));
}

/// A closed card that a person holds, and whose reporter was not told of its decline, is told as taken and not as closed, since its hand-back begins that telling; where nothing is left to tell, it is closed, whoever holds it.
///
/// Scenario: a card that an agent looked at was taken 70 seconds after noon, declined at 75, and dropped. It is asked about as it stands; where the program fails at it, and where no engine has the lease (of the engine); once it was handed back, at 80; once an agent then told its reporter, and a person took the card again; and one that no agent had looked at, taken, declined and dropped as the first.
///
/// Expected behavior:
/// - the first is taken, since it was dropped, which was the program's next step until then, waits on an engineer, and is at no station; while the program is late or stands still, that is told of it, as of an open one;
/// - handed back, it owes the telling, since the hand-back, and waits on the program;
/// - the last two are closed, since they were dropped, and wait on nobody.
#[test]
fn a_closed_card_that_a_person_holds_with_its_no_untold_is_told_as_taken() {
    let no = |log: Log| {
        let dropped = platform(Role::Intake, Role::Dropped, Code::Declined);
        let log = took(log).person(75, sample("card.declined"));
        log.by(Via::Engine, 76, dropped)
    };
    let of = |log: Log| {
        let mut card = Card::new(log, Role::Dropped);
        card.situation = declined(Role::Dropped);
        card
    };
    let looked_at = || no(over(Kind::Investigate, Ending::Completed));
    let back = || looked_at().person(80, sample("card.handed_back"));
    let telling = begun(2, 1, Kind::Investigate, Occasion::Declined);
    let known = back()
        .by(Via::Engine, 81, telling)
        .by(Via::Engine, 90, ended(2, 1, Ending::Completed))
        .person(95, sample("card.taken"));
    let whole = |card: &Card| {
        let why = card.why().unwrap();
        (why.state.code(), why.state.waits_on(), why.since)
    };

    let held = of(looked_at()).taken();
    let why = held.why().unwrap();
    assert_eq!((why.station, why.key), (None, None));
    let taken = (StateCode::Taken, Some(WaitsOn::Engineer), line(76, 6));
    assert_eq!(whole(&held), taken);
    let mut late = held.clone();
    late.unlogged.failing_since = Some(at(3_000));
    assert_eq!(told(&late, NOW), (StateCode::Late, time(3_000)));
    late.unlogged.leased_until = Some(at(3_500));
    assert_eq!(told(&late, NOW), (StateCode::StoodStill, time(3_500)));

    let owed = (
        StateCode::DeclineUntold,
        Some(WaitsOn::Program),
        line(80, 7),
    );
    assert_eq!(whole(&of(back())), owed);
    let closed = |line| (StateCode::Closed, None, line);
    assert_eq!(whole(&of(known).taken()), closed(line(76, 6)));
    assert_eq!(whole(&of(no(new())).taken()), closed(line(76, 4)));
}

/// A card is at the station of its agent while one has it, and else at the station of its column.
///
/// Scenario: a card in intake whose investigation is offered, claimed, and asked to go; one that needs a person after an investigation, and after a build; one in working after a build whose question an investigation of its own was begun for, and ended; and one, taken by a person, in a role that a newer program wrote.
///
/// Expected behavior:
/// - offered, it is at intake; claimed or leaving, at the investigation;
/// - the ones that need a person are where their last session was;
/// - the one in working is at the build, since the investigation worked on the question and not on the card;
/// - the one in a role that the program does not know is at no station, and is told that a person has it.
#[test]
fn a_card_is_at_the_station_of_its_agent_while_one_has_it() {
    let station = |card: Card| card.why().unwrap().station;
    let looked_at = |is| {
        let one = KeptAttempt {
            is,
            ..heard(NOW - 10)
        };
        Card::new(going(Kind::Investigate), Role::Intake).keeping(one)
    };
    let put = |kind| Card::new(over(kind, Ending::Completed), Role::NeedsPerson);
    let answering = begun(2, 2, Kind::Investigate, Occasion::Consulted);
    let answered = over(Kind::Build, Ending::Completed)
        .by(Via::Engine, 40, answering)
        .by(Via::Engine, 50, ended(2, 1, Ending::Completed))
        .by(Via::Engine, 50, sample("consult.unanswered"));
    let mut newer = Card::new(took(new()), Role::Intake).taken();
    newer.situation.role = Open::Unknown(json!("newer"));

    assert_eq!(station(looked_at(Attempt::Offered)), Some(Station::Intake));
    assert_eq!(
        station(looked_at(Attempt::Claimed)),
        Some(Station::Investigate)
    );
    assert_eq!(
        station(looked_at(Attempt::Leaving)),
        Some(Station::Investigate)
    );
    assert_eq!(station(put(Kind::Investigate)), Some(Station::Investigate));
    assert_eq!(station(put(Kind::Build)), Some(Station::Build));
    assert_eq!(
        station(Card::new(answered, Role::Working)),
        Some(Station::Build)
    );
    let why = newer.why().unwrap();
    assert_eq!((why.state.code(), why.station), (StateCode::Taken, None));
}
