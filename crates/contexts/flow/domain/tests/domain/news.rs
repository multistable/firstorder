// SPDX-License-Identifier: Apache-2.0
//! News: which lines (of the log) wake a session or ride to its next turn, how long news gathers, and that what a turn was begun on wakes its session no more.

use firstorder_flow_domain::{Begin, News, Step, news, next_step};
use serde_json::json;
use wire::access::Kind;
use wire::board::{Role, Via};
use wire::flow::{Ending, Occasion};
use wire::log::Event;
use wire::{Open, Sample};

use crate::fixtures::{
    Log, at, ended, newer_end, sample, session, situation, started, turn, written,
};

/// Returns what the news' table says of a line (of the log) that a person wrote, by its row: its kind, or an edit that writes a new body.
fn row(line: &str) -> Option<News> {
    match line {
        "comment.added" | "ask.answered" | "card.handed_back" | "card.moved" | "a new body" => {
            Some(News::Wakes)
        }
        "card.edited" | "card.assigned" | "card.taken" | "tag.added" | "tag.removed" => {
            Some(News::Rides)
        }
        _ => None,
    }
}

/// Returns the row of the news' table that `event` falls under: its kind, or `a new body` for an edit that writes one.
fn row_of(event: &Event) -> &'static str {
    let body = &serde_json::to_value(event).unwrap()["payload"]["body"];
    if event.kind() == "card.edited" && body.is_string() {
        "a new body"
    } else {
        event.kind()
    }
}

/// Each line (of the log) is news as its row of the news' table says, where a person wrote it, by their own hand or by their laptop's session, and no news where an agent's turn, an extension, an automation or the program did.
///
/// Scenario: each sample event of every kind is written through each door: the page, the command line, Linear, Slack, a door that a newer program knows, a laptop, a turn, an extension, an automation and the program itself.
///
/// Expected behavior:
/// - through the first six, a person's comment, an answer, a hand-back, a move and an edit of the body wake; an edit of anything else, a new engineer, a take and a tag added or removed ride; every other kind is no news;
/// - through the last four, no line (of the log) is news;
/// - the samples hold every kind of the log.
#[test]
fn each_line_of_the_log_is_news_as_its_row_says() {
    let people = [
        Open::Known(Via::Page),
        Open::Known(Via::Cli),
        Open::Known(Via::Linear),
        Open::Known(Via::Slack),
        Open::Unknown(json!("newer")),
        Open::Known(Via::Laptop),
    ];
    let others = [Via::Turn, Via::Extension, Via::Automation, Via::Engine];
    let mut kinds = Vec::new();

    for event in Event::samples() {
        let kind = event.kind();
        for via in &people {
            let line = written(1, via.clone(), 0, event.clone());
            assert_eq!(news(&line), row(row_of(&event)), "{kind} through {via:?}");
        }
        for via in others {
            let line = written(1, Open::Known(via), 0, event.clone());
            assert_eq!(news(&line), None, "{kind} through {via:?}");
        }
        kinds.push(kind);
    }
    kinds.dedup();
    assert_eq!(kinds.len(), Event::KINDS.len());
}

/// Returns the step at `now` of an accepted card in working whose build ran one turn in session 1, which read nothing, and that then heard `lines`, each a person's line (of the log) `s` seconds after noon.
fn heard(lines: &[(u32, Event)], now: u32) -> Step {
    let log = lines.iter().cloned().fold(
        Log::default()
            .program(started(1, 1, Kind::Build))
            .program(ended(1, 1, Ending::Completed)),
        |log, (s, event)| log.person(s, event),
    );
    next_step(&log.run(), &situation(Role::Working), at(now))
}

/// Returns the step that begins the build's second turn, for news, in session 1.
fn woken() -> Step {
    Step::Begin(Begin {
        turn: turn(2),
        session: session(1),
        kind: Kind::Build,
        occasion: Occasion::News,
    })
}

/// News gathers until ten seconds after its last line (of the log) that wakes, and never past thirty seconds after its first; one that rides does not draw it out.
///
/// Scenario: a build's session, which read nothing after its turn, hears a person's comment at noon; then the same and a comment 8 seconds after; then comments at noon and 8, 16 and 24 seconds after; then a comment at noon and a tag 5 seconds after. Each is asked its step before and at the time that its news gathers.
///
/// Expected behavior:
/// - one comment gathers 10 seconds after noon, two 18 seconds after, four 30 seconds after, and a comment with a tag 10 seconds after;
/// - before that time, the step waits until it; at it, the build's second turn begins, for news, in session 1.
#[test]
fn news_gathers_ten_seconds_after_its_last_line_of_the_log_and_never_past_thirty_after_its_first() {
    let comment = || sample("comment.added");
    for (lines, gathers) in [
        (vec![(0, comment())], 10),
        (vec![(0, comment()), (8, comment())], 18),
        (
            vec![
                (0, comment()),
                (8, comment()),
                (16, comment()),
                (24, comment()),
            ],
            30,
        ),
        (vec![(0, comment()), (5, sample("tag.added"))], 10),
    ] {
        assert_eq!(
            heard(&lines, gathers - 1),
            Step::Wait {
                until: Some(at(gathers))
            },
            "{gathers}"
        );
        assert_eq!(heard(&lines, gathers), woken(), "{gathers}");
    }
}

/// A line (of the log) written before the start of a session's last turn wakes it no more, and one that its turn read wakes it no more; one written after both wakes it.
///
/// Scenario: a person comments on a card, and then a build's turn starts in session 1 and completes, naming nothing read; on another card, a turn starts, the person comments while it runs, and it completes; on a third, the person comments while it runs, it ends with a result that read through the comment, and the card is handed on. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - the first card waits for no time: the comment came before its turn began;
/// - the second card begins the build's second turn, for news, in session 1;
/// - the third card waits for no time: its turn read the comment.
#[test]
fn a_line_of_the_log_before_the_start_of_its_sessions_last_turn_wakes_it_no_more() {
    let card = situation(Role::Working);
    let before = Log::default()
        .person(0, sample("comment.added"))
        .program(started(1, 1, Kind::Build))
        .program(ended(1, 1, Ending::Completed));
    let during = Log::default()
        .program(started(1, 1, Kind::Build))
        .person(0, sample("comment.added"))
        .program(ended(1, 1, Ending::Completed));
    let read = Log::default()
        .program(started(1, 1, Kind::Build))
        .person(0, sample("comment.added"))
        .program(newer_end(1, 1, 2))
        .program(sample("card.handed_on"));

    assert_eq!(
        next_step(&before.run(), &card, at(60)),
        Step::Wait { until: None }
    );
    assert_eq!(next_step(&during.run(), &card, at(60)), woken());
    assert_eq!(
        next_step(&read.run(), &card, at(60)),
        Step::Wait { until: None }
    );
}

/// A laptop's session acts for its person, so its answer to the agent's question wakes the card's session as its person's would; an agent's turn's answer wakes none.
///
/// Scenario: a build's session, which read nothing after its turn, hears an answer to its question at noon, given from a person's laptop; on another card, the same answer written by an agent's turn. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - the laptop's answer begins the build's second turn, for news, in session 1;
/// - the turn's answer leaves the card waiting for no time.
#[test]
fn a_laptops_answer_wakes_the_session_as_its_persons_does() {
    let ran = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(ended(1, 1, Ending::Completed));
    let card = situation(Role::Working);
    let laptop = ran.clone().by(Via::Laptop, 0, sample("ask.answered"));
    let turn = ran.by(Via::Turn, 0, sample("ask.answered"));

    assert_eq!(next_step(&laptop.run(), &card, at(60)), woken());
    assert_eq!(
        next_step(&turn.run(), &card, at(60)),
        Step::Wait { until: None }
    );
}
