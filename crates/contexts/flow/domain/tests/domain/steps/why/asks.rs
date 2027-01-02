// SPDX-License-Identifier: Apache-2.0
//! Since when a card is as it is told once an ask of its stands no more: by the line (of the log) that settled the ask, be it the ask's own or the yes that it asked for.

use firstorder_flow_domain::Decided;
use serde_json::json;
use wire::access::Kind;
use wire::board::{AskId, Grounds, Role, Via, Why as Code};
use wire::flow::{Ending, Occasion, StateCode};
use wire::log::Event;

use super::ended::{Comes, Then, asking, gone, offered_next, told_along};
use super::{Card, asked, line, over};
use crate::fixtures::{begun, ended, into, moved, platform, sample};

/// Returns the line (of the log) that withdraws the ask numbered `n`: the first sample, of that ask.
pub(super) fn withdrawn(n: u128) -> Event {
    let mut line = serde_json::to_value(sample("ask.withdrawn")).unwrap();
    line["payload"]["ask"] = json!(AskId::numbered(n));
    serde_json::from_value(line).unwrap()
}

/// Has the asks `open` stand on `card`, and the ask numbered 21, which asked for a yes, be settled.
fn less_the_yes(card: &mut Card, open: &[u128]) {
    asking(card, open, &[21]);
    card.detail.asked_for_a_yes = vec![AskId::numbered(21)];
}

/// Has `card` carry a yes, and the asks `open` stand on it.
fn accept(card: &mut Card, open: &[u128]) {
    less_the_yes(card, open);
    card.situation.decided = Decided::Yes;
}

/// Returns a card with no yes that an agent looked at, and that needs a person.
fn put_to_a_person() -> Card {
    let log = over(Kind::Investigate, Ending::Completed);
    Card::new(log, Role::NeedsPerson).undecided()
}

/// A withdrawn ask is counted for what is told once it stands no more, another ask too, and for nothing while an ask that was put before it stands.
///
/// Scenario: on a built card three asks are put, 40, 50 and 55 seconds after noon. The second is withdrawn at 60, the first at 70, and the last at 80. The card is asked about after each line, an hour after noon.
///
/// Expected behavior:
/// - it waits for an answer since the first was put, which neither the two put after it nor the withdrawal of the second changes;
/// - once the first is withdrawn, it waits for an answer since then, and not since the last was put;
/// - once the last is, nothing new has come, since then.
#[test]
fn a_withdrawn_ask_is_counted_only_for_what_is_told_after_it() {
    let (turn, page) = (Via::Turn, Via::Page);
    let built = Card::new(over(Kind::Build, Ending::Completed), Role::Working);
    let one: Then = |card| asking(card, &[21], &[]);
    let two: Then = |card| asking(card, &[21, 22], &[]);
    let three: Then = |card| asking(card, &[21, 22, 23], &[]);
    let less_the_second: Then = |card| asking(card, &[21, 23], &[22]);
    let the_last: Then = |card| asking(card, &[23], &[21, 22]);
    let none: Then = |card| asking(card, &[], &[21, 22, 23]);
    let asks = Some(StateCode::Asked);
    let new = Some(StateCode::NothingNew);

    let (told, ruled) = told_along(
        (built, (StateCode::NothingNew, line(30, 3))),
        vec![
            (40, turn, asked(21), one, asks),
            (50, turn, asked(22), two, None),
            (55, turn, asked(23), three, None),
            (60, page, withdrawn(22), less_the_second, None),
            (70, page, withdrawn(21), the_last, asks),
            (80, page, withdrawn(23), none, new),
        ],
    );

    assert_eq!(told, ruled);
}

/// A yes settles the ask that asked for it with no line of the ask's own, and is counted for what is told after that ask, another ask too; where that ask was withdrawn before the yes, it is counted for nothing.
///
/// Scenario: a card with no yes that an agent looked at needs a person. Its yes is asked for 60 seconds after noon, and an engineer accepts the card where it stands at 80; in a second case another thing is asked too, at 65; and in a third the ask for the yes is withdrawn at 70, before the card is accepted. Each is asked about after each line, an hour after noon.
///
/// Expected behavior:
/// - each waits for an answer since its yes was asked for, which the second ask does not change;
/// - once it is accepted, nothing new has come to the first since that yes, and the second waits for its other answer since that yes, and not since that was asked for;
/// - nothing new has come to the third since the withdrawal, which the yes does not change.
#[test]
fn a_yes_is_counted_for_what_is_told_after_the_ask_for_it() {
    let (turn, page) = (Via::Turn, Via::Page);
    let yes = || sample("card.accepted");
    let asks_for_it: Then = |card| asking(card, &[21], &[]);
    let and_another: Then = |card| asking(card, &[21, 22], &[]);
    let asks_no_more: Then = |card| less_the_yes(card, &[]);
    let accepted: Then = |card| accept(card, &[]);
    let accepted_and_asks: Then = |card| accept(card, &[22]);
    let waits = Some(StateCode::Asked);
    let new = Some(StateCode::NothingNew);
    let cases: [Vec<Comes>; 3] = [
        vec![
            (60, turn, asked(21), asks_for_it, waits),
            (80, page, yes(), accepted, new),
        ],
        vec![
            (60, turn, asked(21), asks_for_it, waits),
            (65, turn, asked(22), and_another, None),
            (80, page, yes(), accepted_and_asks, waits),
        ],
        vec![
            (60, turn, asked(21), asks_for_it, waits),
            (70, page, withdrawn(21), asks_no_more, new),
            (80, page, yes(), accepted, None),
        ],
    ];

    let first = (StateCode::NothingNew, line(30, 3));
    let along = cases.map(|comes| told_along((put_to_a_person(), first), comes));
    let (told, ruled): (Vec<_>, Vec<_>) = along.into_iter().unzip();

    assert_eq!(told, ruled);
}

/// Has `card` be closed by the no that was said on it, and the ask for its yes be settled by that no.
fn drop_it(card: &mut Card) {
    less_the_yes(card, &[]);
    card.situation.role = Role::Dropped.into();
    card.situation.closed = true;
    card.situation.decided = Decided::No;
    card.situation.offered.clear();
}

/// A yes ends no ask that a no settled before it: what is told of a card that was declined and opened again is so since it was opened, or since what came after, whenever it is accepted then.
///
/// Scenario: a card with no yes that an agent looked at needs a person. Its yes is asked for 60 seconds after noon; an engineer declines it at 65, and the program drops it at 66. It is opened again at 70, its no standing, and moved to need a person again at 71; an agent looks at it from 75 to 80, and an engineer accepts it where it stands at 90. It is asked about after each line, an hour after noon.
///
/// Expected behavior:
/// - it waits for an answer since its yes was asked for; its next step is owed since the no; and its reporter is still to be told of that since it was dropped;
/// - an agent is called for it since it was opened again, and then since that move, and its turn is in line since it began;
/// - nothing new has come to it since that look ended, which the yes does not change.
#[test]
fn a_yes_after_a_no_ends_no_ask() {
    let (page, engine) = (Via::Page, Via::Engine);
    let asks_for_it: Then = |card| asking(card, &[21], &[]);
    let declined: Then = |card| {
        less_the_yes(card, &[]);
        card.situation.decided = Decided::No;
        card.situation.offered = vec![into(Role::Dropped, Code::Declined)];
    };
    let open: Then = |card| {
        card.situation.role = Role::Intake.into();
        card.situation.closed = false;
    };
    let to_a_person: Then = |card| card.situation.role = Role::NeedsPerson.into();
    let accepted: Then = |card| accept(card, &[]);
    let drops = platform(Role::NeedsPerson, Role::Dropped, Code::Declined);
    let moves = moved(Role::Intake, Role::NeedsPerson, Grounds::Own);
    let looks = begun(2, 1, Kind::Investigate, Occasion::Reopened);
    let calling = Some(StateCode::Calling);

    let (told, ruled) = told_along(
        (put_to_a_person(), (StateCode::NothingNew, line(30, 3))),
        vec![
            (
                60,
                Via::Turn,
                asked(21),
                asks_for_it,
                Some(StateCode::Asked),
            ),
            (
                65,
                page,
                sample("card.declined"),
                declined,
                Some(StateCode::NextStepOwed),
            ),
            (66, engine, drops, drop_it, Some(StateCode::DeclineUntold)),
            (70, page, sample("card.reopened"), open, calling),
            (71, page, moves, to_a_person, calling),
            (75, engine, looks, offered_next, Some(StateCode::InLine)),
            (
                80,
                engine,
                ended(2, 1, Ending::Completed),
                gone,
                Some(StateCode::NothingNew),
            ),
            (90, page, sample("card.accepted"), accepted, None),
        ],
    );

    assert_eq!(told, ruled);
}

/// An ask that an act settled with no line of the ask's own, and that asked for no yes, is counted for nothing, and nor is a yes after it: no line that the flow reads says since when it stands no more.
///
/// Scenario: a card with no yes that an agent looked at, until 30 seconds after noon, needs a person. Its sign-off is asked for at 60, and given at 70; the card is accepted at 80. It is asked about an hour after noon.
///
/// Expected behavior:
/// - nothing new has come to it since the look ended, which the sign-off, its ask and the yes do not change.
#[test]
fn an_ask_that_a_sign_off_settled_is_counted_for_nothing() {
    let mut card = put_to_a_person();
    card.log = (card.log.by(Via::Turn, 60, asked(21)))
        .person(70, sample("check.set"))
        .person(80, sample("card.accepted"));
    asking(&mut card, &[], &[21]);
    card.situation.decided = Decided::Yes;

    let why = card.why().unwrap();

    assert_eq!(
        (why.state.code(), why.since),
        (StateCode::NothingNew, line(30, 3))
    );
}
