// SPDX-License-Identifier: Apache-2.0
//! The occasions of a turn and the session that it begins in: the telling of a decline, an opening again, a first session and news that wakes, each in the session of its kind with the greatest number, or a new one. The turns of a consult are in `consults`, and the build that its answer owes in `answers`.

mod answers;
mod consults;

use firstorder_flow_domain::{Begin, Decided, Owed, Situation, Step};
use wire::Open;
use wire::access::Kind;
use wire::board::{Grounds, Role, Via, Why};
use wire::flow::{Ending, Occasion};
use wire::log::Event;

use crate::fixtures::{
    Log, actor, at, begun, created, created_for, declined, dropped, ended, given_to, held, moved,
    next_step, person, platform, sample, session, situation, started, stopping, turn,
};

/// Returns the step that begins turn `n` in session `s`, of `kind`, for `occasion`.
fn begin(n: u32, s: u32, kind: Kind, occasion: Occasion) -> Step {
    Step::Begin(Begin {
        turn: turn(n),
        session: session(s),
        kind,
        occasion,
    })
}

/// Returns the platform's move of a declined card from waiting for a yes into dropped, for `declined`.
fn declined_by_the_platform() -> Event {
    platform(Role::WaitingForYes, Role::Dropped, Why::Declined)
}

/// Returns a log in which an investigation ran its first turn in session 1, and a build its second in session 2.
fn built() -> Log {
    Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
        .program(started(2, 2, Kind::Build))
        .program(ended(2, 1, Ending::Completed))
}

/// Each occasion begins the turn that it owes, of the kind that the card's role gives, the first that holds of a decline to tell, a reopen, a first session and news that wakes.
///
/// Scenario: a card in intake that no turn worked; a card in working, with a yes, whose investigation alone ran; an investigated card declined and dropped, with a person's comment after; a built card opened again into working, with a comment after; an investigated card opened again into intake; a built card that a lost turn handed on to a person, who then commented. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - the card in intake begins an investigation's first session, as turn 1 in session 1;
/// - the card in working begins a build's first session, as turn 2 in session 2;
/// - the dropped card begins turn 2, to tell its decline, in the investigation's session 1;
/// - the card opened into working begins turn 3, for its reopen, in the build's session 2, over the comment;
/// - the card opened into intake begins turn 2, for its reopen, in the investigation's session 1;
/// - the card that needs a person begins turn 4, of the kind that acted last, a build, for the news, in session 2.
#[test]
fn each_occasion_begins_the_turn_that_it_owes() {
    let investigated = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed));
    let cases: [(&str, Log, Situation, Step); 6] = [
        (
            "a card that no turn worked",
            Log::default(),
            situation(Role::Intake),
            begin(1, 1, Kind::Investigate, Occasion::First),
        ),
        (
            "a card past the gate",
            investigated.clone(),
            situation(Role::Working),
            begin(2, 2, Kind::Build, Occasion::First),
        ),
        (
            "a declined card",
            investigated
                .clone()
                .person(0, sample("card.declined"))
                .program(declined_by_the_platform())
                .person(5, sample("comment.added")),
            declined(Role::Dropped),
            begin(2, 1, Kind::Investigate, Occasion::Declined),
        ),
        (
            "a card opened again into working",
            built()
                .person(0, sample("card.reopened"))
                .person(5, sample("comment.added")),
            situation(Role::Working),
            begin(3, 2, Kind::Build, Occasion::Reopened),
        ),
        (
            "a card opened again into intake",
            investigated.person(0, sample("card.reopened")),
            situation(Role::Intake),
            begin(2, 1, Kind::Investigate, Occasion::Reopened),
        ),
        (
            "a card that needs a person",
            built()
                .program(started(3, 2, Kind::Build))
                .program(ended(3, 1, Ending::Lost))
                .program(sample("card.handed_on"))
                .person(0, sample("comment.added")),
            situation(Role::NeedsPerson),
            begin(4, 2, Kind::Build, Occasion::News),
        ),
    ];

    for (name, log, card, expected) in cases {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
}

/// A role that gives no kind begins no turn, whatever news wakes its card: awaiting sign-off.
///
/// Scenario: a built card in awaiting sign-off hears a person's comment, and is asked its step a minute after noon.
///
/// Expected behavior:
/// - the card waits for a line (of the log), and begins no turn for the news.
#[test]
fn a_role_that_gives_no_kind_begins_no_turn() {
    assert_eq!(
        next_step(
            &built().person(5, sample("comment.added")).run(),
            &situation(Role::AwaitingSignoff),
            at(60)
        ),
        Step::Wait { until: None }
    );
}

/// A turn for a decline or a reopen pays what its line (of the log) owed once; a decline is told only on a closed card that the program holds, and that a turn acted on.
///
/// Scenario: an investigated card is declined and dropped, and its telling turn begins and ends; a built card is opened again into working, and its reopen's turn begins and ends; a card that no turn worked is declined and dropped; an investigated card is declined and dropped, and a person holds it; an investigated card in working, gated, is declined. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - the dropped card retires its run once its decline was told;
/// - the reopened card waits for no time once its reopen's turn ended;
/// - the card that no turn acted on, and the card that a person holds, each retire their run;
/// - the card in working waits for no time: it is open, and carries a no.
#[test]
fn a_turn_for_a_decline_or_a_reopen_pays_what_its_line_of_the_log_owed_once() {
    let told = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
        .person(0, sample("card.declined"))
        .program(declined_by_the_platform())
        .program(begun(2, 1, Kind::Investigate, Occasion::Declined))
        .program(ended(2, 1, Ending::Completed));
    let reopened = built()
        .person(0, sample("card.reopened"))
        .program(begun(3, 2, Kind::Build, Occasion::Reopened))
        .program(ended(3, 1, Ending::Completed));
    let untold = Log::default()
        .person(0, sample("card.declined"))
        .program(declined_by_the_platform());
    let said_no = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
        .person(0, sample("card.declined"));
    let taken = Situation {
        holder: Open::Known(person()),
        ..declined(Role::Dropped)
    };
    let refused = Situation {
        decided: Decided::No,
        ..situation(Role::Working)
    };

    assert_eq!(
        next_step(&told.run(), &declined(Role::Dropped), at(60)),
        Step::Retire
    );
    assert_eq!(
        next_step(&reopened.run(), &situation(Role::Working), at(60)),
        Step::Wait { until: None }
    );
    assert_eq!(
        next_step(&untold.run(), &declined(Role::Dropped), at(60)),
        Step::Retire
    );
    assert_eq!(
        next_step(
            &said_no.clone().program(declined_by_the_platform()).run(),
            &taken,
            at(60)
        ),
        Step::Retire
    );
    assert_eq!(
        next_step(&said_no.run(), &refused, at(60)),
        Step::Wait { until: None }
    );
}

/// A turn begins in the session of its kind with the greatest number, or in a new one numbered past every session of the card.
///
/// Scenario: an investigation ran turns in sessions 1 and 3, and a person then commented; the card is asked its step in intake, and in working with a yes, a minute after noon.
///
/// Expected behavior:
/// - in intake, turn 3 begins for the news in session 3, the investigation's with the greatest number;
/// - in working, turn 3 begins a build's first session as session 4, past session 3.
#[test]
fn a_turn_begins_in_the_greatest_session_of_its_kind_or_one_past_every_session() {
    let run = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
        .program(started(2, 3, Kind::Investigate))
        .program(ended(2, 1, Ending::Completed))
        .person(0, sample("comment.added"))
        .run();

    assert_eq!(
        next_step(&run, &situation(Role::Intake), at(60)),
        begin(3, 3, Kind::Investigate, Occasion::News)
    );
    assert_eq!(
        next_step(&run, &situation(Role::Working), at(60)),
        begin(3, 4, Kind::Build, Occasion::First)
    );
}

/// A turn that a stop ended is owed again, for its own occasion and in its own session, once nothing that stops a turn stands, with no news: a hold lifted, or a card handed back; and not where the card's role now gives another kind, nor a decline's telling on a card that is open again.
///
/// Scenario: a hold of turns stands on a card in working while a build's first turn goes, and the program stops it; the card is asked its step while the hold stands, and after a person removes a tag at noon and the hold no longer stands; a build's turn for a comment is stopped the same way, and the hold lifted; the build's turn begun again then completes; a person moves a stopped build's card from working into intake; a decline's telling on a dropped card is stopped while a person holds the card, and the card is handed back; the same telling is stopped, and the person moves the card from dropped into intake and hands it back. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - while the hold stands, the card waits for no time; once it no longer stands, turn 2 begins again in the build's session 1, for its first session, with no news;
/// - the turn for the comment begins again as turn 3, for news, in session 1;
/// - once the turn begun again has completed, the card waits for no time;
/// - the card moved into intake begins an investigation's first session, as session 2, and not the build again;
/// - the handed-back card begins turn 3, to tell its decline, in the investigation's session 1;
/// - the card moved into intake begins turn 3 in session 1 for the news of its move and its hand-back, and tells no decline.
#[test]
fn a_turn_that_a_stop_ended_is_owed_again_once_nothing_stops_it() {
    let holding = held(situation(Role::Working));
    let held = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(stopping(1, 1))
        .program(ended(1, 1, Ending::Stopped));
    let lifted = held.clone().person(0, sample("tag.removed"));
    let news = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(ended(1, 1, Ending::Completed))
        .person(0, sample("comment.added"))
        .program(begun(2, 1, Kind::Build, Occasion::News))
        .program(stopping(2, 1))
        .program(ended(2, 1, Ending::Stopped))
        .person(5, sample("tag.removed"));
    let redone = lifted
        .clone()
        .program(begun(2, 1, Kind::Build, Occasion::First))
        .program(ended(2, 1, Ending::Completed));
    let telling = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
        .person(0, sample("card.declined"))
        .program(declined_by_the_platform())
        .program(begun(2, 1, Kind::Investigate, Occasion::Declined))
        .program(stopping(2, 1))
        .program(ended(2, 1, Ending::Stopped));
    let reopened = telling
        .clone()
        .person(0, moved(Role::Dropped, Role::Intake, Grounds::Own))
        .person(0, sample("card.handed_back"));
    let telling = telling.person(0, sample("card.handed_back"));
    let working = situation(Role::Working);
    let cases: [(&str, Log, Situation, Step); 7] = [
        ("held", held.clone(), holding, Step::Wait { until: None }),
        (
            "lifted",
            lifted,
            working.clone(),
            begin(2, 1, Kind::Build, Occasion::First),
        ),
        (
            "news",
            news,
            working.clone(),
            begin(3, 1, Kind::Build, Occasion::News),
        ),
        ("redone", redone, working, Step::Wait { until: None }),
        (
            "moved into intake",
            held.person(0, moved(Role::Working, Role::Intake, Grounds::Own)),
            situation(Role::Intake),
            begin(2, 2, Kind::Investigate, Occasion::First),
        ),
        (
            "a telling handed back",
            telling,
            declined(Role::Dropped),
            begin(3, 1, Kind::Investigate, Occasion::Declined),
        ),
        (
            "a telling's card moved into intake",
            reopened,
            declined(Role::Intake),
            begin(3, 1, Kind::Investigate, Occasion::News),
        ),
    ];

    for (name, log, card, expected) in cases {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
}

/// A no said by an engineer's move of the card into dropped owes its reporter the telling, as a no by `decline` does; the reporter's withdrawal, by their own move or, in an old log, by a turn's on their cited words, owes none, nor does a move into dropped from past the gate, which says no no.
///
/// Scenario: a card that actor 7 reported and owns is investigated in session 1, and then moved into dropped out of waiting for a yes: by actor 5, an engineer, on their own right, after which it carries a no; by actor 7, its reporter; and by a turn, citing a comment, as an older program wrote it. Another such card is moved into dropped out of working by actor 5. A card that no turn worked is moved into dropped out of waiting for a yes by actor 5, after which it carries a no. Each is asked its step a minute after noon, in dropped, carrying what was decided before the move where the move decides nothing.
///
/// Expected behavior:
/// - the engineer's move out of waiting for a yes owes the telling, and begins turn 2 to tell the decline, in the investigation's session 1;
/// - the reporter's move, the turn's, the move out of working and the card that no turn worked each owe nothing, and retire their run.
#[test]
fn a_no_said_by_a_move_owes_the_telling_and_a_withdrawal_none() {
    let reported = Log::default().program(created(actor(7)));
    let investigated = reported
        .clone()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed));
    let comment = "00000000-0000-0000-0000-000000000021".parse().unwrap();
    let awaited = Situation {
        decided: Decided::Awaited,
        ..declined(Role::Dropped)
    };
    let by = |log: &Log, who: u32, via: Via, from: Role, grounds: Grounds| {
        log.clone()
            .acted(actor(who), via, dropped(from, grounds), 0)
    };
    let cases: [(&str, Log, Situation, Option<Owed>, Step); 5] = [
        (
            "an engineer's move",
            by(
                &investigated,
                5,
                Via::Page,
                Role::WaitingForYes,
                Grounds::Own,
            ),
            declined(Role::Dropped),
            Some(Owed::Declined),
            begin(2, 1, Kind::Investigate, Occasion::Declined),
        ),
        (
            "the reporter's move",
            by(
                &investigated,
                7,
                Via::Page,
                Role::WaitingForYes,
                Grounds::Own,
            ),
            awaited.clone(),
            None,
            Step::Retire,
        ),
        (
            "a turn's move on cited words, in an old log",
            by(
                &investigated,
                9,
                Via::Turn,
                Role::WaitingForYes,
                Grounds::Cited(comment),
            ),
            awaited.clone(),
            None,
            Step::Retire,
        ),
        (
            "an engineer's move out of working",
            by(&investigated, 5, Via::Page, Role::Working, Grounds::Own),
            awaited,
            None,
            Step::Retire,
        ),
        (
            "an engineer's move of a card that no turn worked",
            by(&reported, 5, Via::Page, Role::WaitingForYes, Grounds::Own),
            declined(Role::Dropped),
            None,
            Step::Retire,
        ),
    ];

    for (name, log, card, owed, expected) in cases {
        let run = log.run();

        assert_eq!(run.owed, owed, "{name}");
        assert_eq!(next_step(&run, &card, at(60)), expected, "{name}");
    }
}

/// The move into dropped of whoever owns the card then is their withdrawal, as its reporter's is, and owes no telling; anyone else's is a no that owes it, though they owned the card before it was given to another.
///
/// Scenario: a card is investigated in session 1 and then moved into dropped out of waiting for a yes, by a person's own right. Actor 7 reported each card. One names actor 5 as its owner, and is moved by 5, by 7 and by 6; the same card is given to actor 8 before it is moved by 8, by 5 and by 7; and one names no owner, as an earlier program wrote it, and is moved by 5 and by 7. Each is asked what it owes.
///
/// Expected behavior:
/// - the owner's move, its new owner's after the giving, and the reporter's in each case owe nothing;
/// - the move of actor 6, that of actor 5 once 8 owns the card, and that of actor 5 where the line names no owner each owe the telling of the decline.
#[test]
fn the_move_of_whoever_owns_the_card_then_is_a_withdrawal_and_owes_no_telling() {
    let investigated = |created: Event| {
        Log::default()
            .program(created)
            .program(started(1, 1, Kind::Investigate))
            .program(ended(1, 1, Ending::Completed))
    };
    let fives = investigated(created_for(actor(7), Some(actor(5))));
    let given = fives.clone().person(0, given_to(actor(8)));
    let older = investigated(created_for(actor(7), None));
    let cases: [(&str, &Log, u32, Option<Owed>); 8] = [
        ("its owner", &fives, 5, None),
        ("its reporter, who does not own it", &fives, 7, None),
        ("an engineer", &fives, 6, Some(Owed::Declined)),
        ("its new owner", &given, 8, None),
        ("its owner before", &given, 5, Some(Owed::Declined)),
        ("its reporter, once it was given", &given, 7, None),
        (
            "an engineer, of a card whose line names no owner",
            &older,
            5,
            Some(Owed::Declined),
        ),
        (
            "its reporter, of a card whose line names no owner",
            &older,
            7,
            None,
        ),
    ];

    for (name, log, who, owed) in cases {
        let run = log
            .clone()
            .acted(
                actor(who),
                Via::Page,
                dropped(Role::WaitingForYes, Grounds::Own),
                0,
            )
            .run();

        assert_eq!(run.owed, owed, "{name}");
    }
}

/// A no is told only while the card still carries it, and a no that no turn acted on owes no telling, then or later.
///
/// Scenario: while an investigation's first turn runs on a card that waits for a yes, an engineer declines it and then accepts it; the turn completes, the platform moves the card into waiting to start, a build runs in session 2, and the card closes in done, carrying the yes. Another card that actor 7 reported, which no turn worked, is moved into dropped out of waiting for a yes by actor 5, an engineer, and back into intake by them; an investigation runs, and its reporter moves it into dropped, where it still carries the no. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - the done card retires its run, with no telling of the no that the yes undid;
/// - the card that its reporter withdrew retires its run, with no telling of the no that no turn acted on.
#[test]
fn a_no_is_told_only_while_it_stands_and_one_that_no_turn_acted_on_owes_nothing() {
    let undone = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .person(0, sample("card.declined"))
        .person(0, sample("card.accepted"))
        .program(ended(1, 1, Ending::Completed))
        .program(platform(
            Role::WaitingForYes,
            Role::WaitingToStart,
            Why::Accepted,
        ))
        .program(started(2, 2, Kind::Build))
        .program(ended(2, 1, Ending::Completed))
        .person(0, sample("card.closed"));
    let withdrawn = Log::default()
        .program(created(actor(7)))
        .acted(
            actor(5),
            Via::Page,
            dropped(Role::WaitingForYes, Grounds::Own),
            0,
        )
        .acted(
            actor(5),
            Via::Page,
            moved(Role::Dropped, Role::Intake, Grounds::Own),
            0,
        )
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
        .acted(actor(7), Via::Page, dropped(Role::Intake, Grounds::Own), 0);

    assert_eq!(
        next_step(&undone.run(), &situation(Role::Done), at(60)),
        Step::Retire
    );
    assert_eq!(
        next_step(&withdrawn.run(), &declined(Role::Dropped), at(60)),
        Step::Retire
    );
}
