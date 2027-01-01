// SPDX-License-Identifier: Apache-2.0
//! Which of several tags that hold a card's turns is told, and since when a card is as it is told once a tag, or a person, let it go.

use wire::access::Kind;
use wire::board::{Addressee, AskId, Grounds, Role, Via, Why as Code};
use wire::flow::{Ending, Occasion, Since, StateCode, WaitsOn};
use wire::log::Event;

use super::{Card, asked, building, heard, line, new, over, tagged, untagged};
use crate::fixtures::{Log, begun, ended, into, moved, sample};

/// Returns a card in `role` with the log `log`, under a policy whose tags `night`, `paused` and `quarantined` hold turns.
fn card(log: Log, role: Role) -> Card {
    let mut card = Card::new(log, role);
    card.detail.holds = ["night", "paused", "quarantined"]
        .map(|id| id.parse().unwrap())
        .to_vec();
    card
}

/// Returns the log of a card whose first turn, of `kind`, did its work, as `over` says it.
fn done(kind: Kind) -> Log {
    over(kind, Ending::Completed)
}

/// Returns `log` with the card's move into `to` that its agent makes, 50 seconds after noon.
fn enters(log: Log, to: Role) -> Log {
    log.by(Via::Turn, 50, moved(Role::Intake, to, Grounds::Own))
}

/// Returns `log` with the tag `id` put on the card 70 seconds after noon, and taken off it at 80.
fn on_and_off(log: Log, id: &str) -> Log {
    log.person(70, tagged(id)).person(80, untagged(id))
}

/// Returns `log` with a person's taking of the card 70 seconds after noon, `then`, and its hand-back at 80.
fn taken_and_back(log: Log, then: Option<Event>) -> Log {
    let mut log = log.person(70, sample("card.taken"));
    if let Some(event) = then {
        log = log.person(75, event);
    }
    log.person(80, sample("card.handed_back"))
}

/// Of several tags that hold a card's turns, the one is told whose sentence stays true while the others stand: `quarantined` before `paused`, and either before any other, whose sentence says that an agent can work on the card again once that tag is off.
///
/// Scenario: a card that was looked at carries, by their ids, `night` and `paused`; those two and `quarantined`; `paused` and `quarantined`; and `night` and `zeal`. Each tag was put on it ten seconds after the one before, the first 40 seconds after noon.
///
/// Expected behavior:
/// - they are told as paused, quarantined, quarantined, and held by `night`, each with that tag as what decides it, and since it was put on.
#[test]
fn of_several_holds_the_one_whose_sentence_stays_true_is_told() {
    let told = |ids: &[&str]| {
        let mut log = done(Kind::Investigate);
        for (n, id) in (4..).zip(ids) {
            log = log.person(n * 10, tagged(id));
        }
        let mut card = card(log, Role::Intake);
        card.situation.turns_held_by = ids.iter().map(|id| id.parse().unwrap()).collect();
        let why = card.why().unwrap();
        (why.state.code(), why.rule.unwrap(), why.since)
    };
    let expected = |code, rule: &str, since: Since| (code, rule.to_owned(), since);

    assert_eq!(
        told(&["night", "paused"]),
        expected(StateCode::Paused, "paused", line(50, 5))
    );
    assert_eq!(
        told(&["night", "paused", "quarantined"]),
        expected(StateCode::Quarantined, "quarantined", line(60, 6))
    );
    assert_eq!(
        told(&["paused", "quarantined"]),
        expected(StateCode::Quarantined, "quarantined", line(50, 5))
    );
    assert_eq!(
        told(&["night", "zeal"]),
        expected(StateCode::HeldByTag, "night", line(40, 4))
    );
}

/// A card is told as paused since the first line that put `paused` on it: a second person's pause, which puts it on again while it stands, moves no time, and a pause after it was taken off does.
///
/// Scenario: a card that was looked at is paused 40 seconds after noon and again at 50; another is paused at 40, resumed at 50 and paused at 60; and on a third the tag is put plain at 40, where it holds nothing, and in effect at 50.
///
/// Expected behavior:
/// - the first is told as paused since 40 seconds after noon, the second since 60 and the third since 50.
#[test]
fn a_second_pause_of_a_card_that_stands_paused_moves_no_time() {
    let told = |lines: Vec<Event>| {
        let log = (4..)
            .zip(lines)
            .fold(done(Kind::Investigate), |log, (n, event)| {
                log.person(n * 10, event)
            });
        let why = card(log, Role::Intake).paused().why().unwrap();
        (why.state.code(), why.since)
    };
    let (on, off) = (|| tagged("paused"), || untagged("paused"));
    let mut plain = on();
    if let Event::TagAdded(added) = &mut plain {
        added.plain = true;
    }

    assert_eq!(told(vec![on(), on()]), (StateCode::Paused, line(40, 4)));
    assert_eq!(
        told(vec![on(), off(), on()]),
        (StateCode::Paused, line(60, 6))
    );
    assert_eq!(told(vec![plain, on()]), (StateCode::Paused, line(50, 5)));
}

/// Returns the cards that a tag or a person held and let go, each with what it is told an hour after noon.
fn let_go() -> Vec<(Card, (StateCode, Since))> {
    let mut nowhere = card(taken_and_back(new(), None), Role::Intake).undecided();
    nowhere.unlogged.pool = None;
    let put = done(Kind::Build).by(Via::Turn, 40, asked(21));
    let mut asks = card(on_and_off(put, "paused"), Role::Working);
    asks.detail.asks = vec![(AskId::numbered(21), Addressee::Engineer.into())];
    let handed = over(Kind::Build, Ending::Failed).by(Via::Engine, 40, sample("card.handed_on"));
    let mut barred = card(
        on_and_off(
            done(Kind::Investigate).person(60, tagged("frozen")),
            "night",
        ),
        Role::Intake,
    )
    .undecided();
    barred.detail.barred_by = Some("frozen".parse().unwrap());
    let accepted = taken_and_back(done(Kind::Investigate), Some(sample("card.accepted")));
    let mut accepted = card(accepted, Role::Intake);
    accepted.situation.offered = vec![into(Role::WaitingToStart, Code::Accepted)];
    let still_paused = enters(done(Kind::Build), Role::Working).person(60, tagged("paused"));
    let signs = |log| card(log, Role::AwaitingSignoff);
    let signoff = || enters(done(Kind::Build), Role::AwaitingSignoff);
    vec![
        (nowhere, (StateCode::NowhereToRun, line(80, 3))),
        (
            card(taken_and_back(new(), None), Role::Intake).undecided(),
            (StateCode::Calling, line(80, 3)),
        ),
        (
            card(on_and_off(done(Kind::Build), "paused"), Role::Working),
            (StateCode::NothingNew, line(80, 5)),
        ),
        (asks, (StateCode::Asked, line(80, 6))),
        (
            card(on_and_off(handed, "quarantined"), Role::Working),
            (StateCode::HandedOn, line(80, 6)),
        ),
        (barred, (StateCode::NobodyAccepts, line(80, 6))),
        (accepted, (StateCode::NextStepOwed, line(80, 6))),
        (
            card(taken_and_back(still_paused, None), Role::Working).paused(),
            (StateCode::Paused, line(80, 7)),
        ),
        (
            signs(on_and_off(signoff(), "night")),
            (StateCode::AwaitsSignoff, line(80, 6)),
        ),
        (
            signs(taken_and_back(signoff(), None)),
            (StateCode::AwaitsSignoff, line(80, 6)),
        ),
    ]
}

/// Returns the cards that what came last did not make as they are: a tag that holds no turns, a hold over a turn that goes on, and whatever came to a card after it entered a column that says what it waits for; each with what it is told an hour after noon.
fn as_before() -> Vec<(Card, (StateCode, Since))> {
    let working = |log| card(log, Role::Working);
    let looked_at = || done(Kind::Investigate);
    let turn = |log: Log, s, kind, occasion| {
        log.by(Via::Engine, 90, begun(2, s, kind, occasion)).by(
            Via::Engine,
            95,
            ended(2, 1, Ending::Completed),
        )
    };
    let talked_of = |kind, to| {
        let log = enters(done(kind), to).person(60, sample("comment.added"));
        turn(log, 1, kind, Occasion::News)
    };
    let reopened = || {
        done(Kind::Build)
            .person(50, sample("card.closed"))
            .person(60, sample("card.reopened"))
    };
    let again = turn(reopened(), 2, Kind::Investigate, Occasion::Reopened);
    let paused_at_work = |role| card(on_and_off(building(), "paused"), role).keeping(heard(3_590));
    let mut begins = paused_at_work(Role::WaitingToStart);
    begins.situation.offered = vec![into(Role::Working, Code::Begun)];
    vec![
        (
            working(on_and_off(done(Kind::Build), "customer")),
            (StateCode::NothingNew, line(30, 3)),
        ),
        (
            paused_at_work(Role::Working),
            (StateCode::AtWork, line(40, 3)),
        ),
        (begins, (StateCode::NextStepOwed, line(40, 3))),
        (
            card(on_and_off(looked_at(), "paused"), Role::Intake).undecided(),
            (StateCode::AwaitsYes, line(10, 1)),
        ),
        (
            card(
                talked_of(Kind::Investigate, Role::WaitingForYes),
                Role::WaitingForYes,
            )
            .undecided(),
            (StateCode::AwaitsYes, line(50, 4)),
        ),
        (
            card(again, Role::Intake).undecided(),
            (StateCode::AwaitsYes, line(60, 5)),
        ),
        (
            card(reopened(), Role::Working).undecided(),
            (StateCode::NoYes, line(60, 5)),
        ),
        (
            card(talked_of(Kind::Build, Role::Landing), Role::Landing),
            (StateCode::Landing, line(50, 4)),
        ),
    ]
}

/// What is told of a card once a tag whose hold stops turns was taken off it, or a person handed it back, is so since then, where that came last; and what neither made so is told since what did.
///
/// Scenario: an hour after noon. Let go at 80 seconds past noon, by a hand-back or by the taking off of a tag that the policy says holds turns: a new card where there is no pool, and where there is one; a built card; one that asks; one that was handed on; one that nobody accepts; one that was accepted while a person held it; one that is paused still; and one that awaits a sign-off, by either. As they were before: a built card that a tag was taken off which holds nothing; a build that goes on, and one whose card is yet to move on, though each was paused for ten seconds; with no yes, a card that was paused as long and never moved, one that moved to wait for its yes and was then commented on and looked at, one that was closed and opened again into intake, and one opened again into working; and one that lands, and was commented on and worked on since.
///
/// Expected behavior:
/// - each of the first is told since the line (of the log) that let it go;
/// - each of the others since its own turn, or, of one that waits for a yes, that has none, or that lands, since the line (of the log) by which it entered its column, else its first.
#[test]
fn a_card_that_was_let_go_is_told_since_then() {
    for (card, expected) in let_go().into_iter().chain(as_before()) {
        let why = card.why().unwrap();
        assert_eq!((why.state.code(), why.since), expected);
    }
}

/// The withdrawal of an ask, and a change of the card's type, are not counted: what is told of a card after either is told since what made it so before.
///
/// Scenario: an hour after noon. A built card in working put an ask 40 seconds after noon, which was withdrawn at 70; and a card that was looked at entered working at 50 seconds, with no yes, and was edited at 70 into a type whose cards ask one.
///
/// Expected behavior:
/// - of the first, nothing new has come, which waits on anyone, since its turn ended;
/// - the second carries no yes, which waits on an engineer, since it entered its column.
#[test]
fn a_withdrawn_ask_and_a_changed_type_move_no_time() {
    let unasked = done(Kind::Build)
        .by(Via::Turn, 40, asked(21))
        .person(70, sample("ask.withdrawn"));
    let gated = enters(done(Kind::Investigate), Role::Working).person(70, sample("card.edited"));

    let told = [
        card(unasked, Role::Working),
        card(gated, Role::Working).undecided(),
    ]
    .map(|card| {
        let why = card.why().unwrap();
        (why.state.code(), why.state.waits_on(), why.since)
    });

    assert_eq!(
        told,
        [
            (StateCode::NothingNew, Some(WaitsOn::Anyone), line(30, 3)),
            (StateCode::NoYes, Some(WaitsOn::Engineer), line(50, 4)),
        ]
    );
}
