// SPDX-License-Identifier: Apache-2.0
//! Since when a card is as it is told, as its lines (of the log) come one by one: what is told changes only at the line that it is then told since, whether that line brought it or ended what was told before it.

use firstorder_flow_domain::{Attempt, Decided};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{Addressee, AskId, Grounds, Holder, Role, TagId, Via};
use wire::flow::{Ending, Occasion, Since, StateCode};
use wire::log::Event;

use super::{Card, NOW, asked, building, heard, line, over, tagged, untagged};
use crate::fixtures::{begun, ended, kept, moved, person, sample};

/// What is told of a card: its code, and since when.
type Told = (StateCode, Since);

/// What the board and the store tell of a card from a line (of the log) on.
type Then = fn(&mut Card);

/// One line (of the log) that comes to a card: how many seconds after noon, through which door, what it says, what is so from then on, and the code that is told of the card then, or none where the line changes nothing of what is told.
type Comes = (u32, Via, Event, Then, Option<StateCode>);

/// Returns what is told of `card`, a card of three lines (of the log) that is told as `first` says, after each of `comes`, and beside it what the rule gives: the code that is written beside each line, since that line, or what was told before it.
fn told_along((mut card, first): (Card, Told), comes: Vec<Comes>) -> (Vec<Told>, Vec<Told>) {
    let told = |card: &Card| {
        let why = card.why().unwrap();
        (why.state.code(), why.since)
    };
    let (mut all, mut ruled) = (vec![told(&card)], vec![first]);
    let mut last = first;
    for (n, (s, via, event, then, code)) in (4..).zip(comes) {
        card.log = card.log.by(via, s, event);
        then(&mut card);
        last = code.map_or(last, |code| (code, line(s, n)));
        all.push(told(&card));
        ruled.push(last);
    }
    (all, ruled)
}

/// Returns the tags `ids`, in their order.
fn tags(ids: &[&str]) -> Vec<TagId> {
    ids.iter().map(|id| id.parse().unwrap()).collect()
}

/// Returns `card` under a policy whose tags `night`, `paused` and `zeal` hold turns.
fn under_holds(mut card: Card) -> Card {
    card.detail.holds = tags(&["night", "paused", "zeal"]);
    card
}

/// Returns a built card in working whose one turn did its work, and what is told of it.
fn built() -> (Card, Told) {
    let card = Card::new(over(Kind::Build, Ending::Completed), Role::Working);
    (under_holds(card), (StateCode::NothingNew, line(30, 3)))
}

/// Returns a card in working whose build a pool has, and what is told of it.
fn at_work() -> (Card, Told) {
    let card = Card::new(building(), Role::Working).keeping(heard(NOW - 10));
    (under_holds(card), (StateCode::AtWork, line(40, 3)))
}

/// Has the tags `ids` hold the turns of `card`, and no other.
fn holding(card: &mut Card, ids: &[&str]) {
    card.situation.turns_held_by = tags(ids);
}

/// Has the asks `open` stand on `card`, for its engineer, and those of `settled` be settled.
fn asking(card: &mut Card, open: &[u128], settled: &[u128]) {
    let ask = |id: &u128| (AskId::numbered(*id), Addressee::Engineer.into());
    card.detail.asks = open.iter().map(ask).collect();
    card.detail.settled = settled.iter().map(|id| AskId::numbered(*id)).collect();
}

/// Has nothing of the board's and the store's change.
const fn the_same(_: &mut Card) {}

/// Has a person hold `card`.
fn take(card: &mut Card) {
    card.situation.holder = Open::Known(person());
}

/// Has the program hold `card`.
fn hand_back(card: &mut Card) {
    card.situation.holder = Open::Known(Holder::Program);
}

/// Has the store keep no attempt of `card`.
fn gone(card: &mut Card) {
    card.unlogged.kept = Vec::new();
}

/// Has the store keep the first attempt of the second turn of `card`, offered.
fn offered_next(card: &mut Card) {
    card.unlogged.kept = vec![kept(2, 1, Attempt::Offered)];
}

/// Returns the line (of the log) that withdraws the ask numbered `n`: the first sample, of that ask.
fn withdrawn(n: u128) -> Event {
    let mut line = serde_json::to_value(sample("ask.withdrawn")).unwrap();
    line["payload"]["ask"] = json!(AskId::numbered(n));
    serde_json::from_value(line).unwrap()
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
    let one: Then = |card| asking(card, &[21], &[]);
    let two: Then = |card| asking(card, &[21, 22], &[]);
    let three: Then = |card| asking(card, &[21, 22, 23], &[]);
    let less_the_second: Then = |card| asking(card, &[21, 23], &[22]);
    let the_last: Then = |card| asking(card, &[23], &[21, 22]);
    let none: Then = |card| asking(card, &[], &[21, 22, 23]);
    let asks = Some(StateCode::Asked);
    let new = Some(StateCode::NothingNew);

    let (told, ruled) = told_along(
        built(),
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

/// The taking off of a tag that holds turns is counted for what is told after that tag, another tag too, and for nothing while a tag that is told before it stands.
///
/// Scenario: `night`, `paused` and `zeal` are put on a built card, 40, 50 and 55 seconds after noon. `night` is taken off at 60, and `paused` at 70; `night` is put on again at 75; `zeal` is taken off at 80, and `night` at 85. The card is asked about after each line, an hour after noon.
///
/// Expected behavior:
/// - it is held by `night` since 40, and paused since 50, which neither `zeal` nor the taking off of `night` changes;
/// - once `paused` is off, it is held by `zeal` since then, and not since `zeal` was put on;
/// - it is held by `night` since that was put on again, whatever becomes of `zeal`; and once `night` is off, nothing new has come, since then.
#[test]
fn a_tag_taken_off_is_counted_only_for_what_is_told_after_it() {
    let page = Via::Page;
    let (on, off) = (tagged, untagged);
    let night: Then = |card| holding(card, &["night"]);
    let and_paused: Then = |card| holding(card, &["night", "paused"]);
    let all: Then = |card| holding(card, &["night", "paused", "zeal"]);
    let less_night: Then = |card| holding(card, &["paused", "zeal"]);
    let zeal: Then = |card| holding(card, &["zeal"]);
    let night_and_zeal: Then = |card| holding(card, &["night", "zeal"]);
    let none: Then = |card| holding(card, &[]);
    let held = Some(StateCode::HeldByTag);
    let paused = Some(StateCode::Paused);
    let new = Some(StateCode::NothingNew);

    let (told, ruled) = told_along(
        built(),
        vec![
            (40, page, on("night"), night, held),
            (50, page, on("paused"), and_paused, paused),
            (55, page, on("zeal"), all, None),
            (60, page, off("night"), less_night, None),
            (70, page, off("paused"), zeal, held),
            (75, page, on("night"), night_and_zeal, held),
            (80, page, off("zeal"), night, None),
            (85, page, off("night"), none, new),
        ],
    );

    assert_eq!(told, ruled);
}

/// A card's opening again is counted for whatever is told of it then, though who holds it and the tags on it stood all along; and so is a move of it out of a column that closes a card.
///
/// Scenario: a person takes a built card 40 seconds after noon, and the tag `night` comes to hold it at 50. It is closed at 60, and opened again at 70; handed back at 80; closed at 90, and moved back into working at 95. The card is asked about after each line, an hour after noon.
///
/// Expected behavior:
/// - it is taken since 40, which the tag does not change, and closed since 60;
/// - opened again, it is taken since then; and handed back, it is held by the tag since then;
/// - closed again, it is so since 90; and moved back into working, it is held by the tag since that move.
#[test]
fn an_opening_again_is_counted_for_whatever_is_told_then() {
    let page = Via::Page;
    let close: Then = |card| {
        card.situation.role = Role::Done.into();
        card.situation.closed = true;
    };
    let open: Then = |card| {
        card.situation.role = Role::Working.into();
        card.situation.closed = false;
    };
    let night: Then = |card| holding(card, &["night"]);
    let out = moved(Role::Done, Role::Working, Grounds::Own);
    let taken = Some(StateCode::Taken);
    let closed = Some(StateCode::Closed);
    let held = Some(StateCode::HeldByTag);

    let (told, ruled) = told_along(
        built(),
        vec![
            (40, page, sample("card.taken"), take, taken),
            (50, page, tagged("night"), night, None),
            (60, page, sample("card.closed"), close, closed),
            (70, page, sample("card.reopened"), open, taken),
            (80, page, sample("card.handed_back"), hand_back, held),
            (90, page, sample("card.closed"), close, closed),
            (95, page, out, open, held),
        ],
    );

    assert_eq!(told, ruled);
}

/// What came to a card while its turn ran is told since the end of that turn, or since the program handed the card on after it, and not since it came: until then the turn was told.
///
/// Scenario: three builds, each claimed 40 seconds after noon. To the first a comment comes at 50; it completes at 60, and the turn that the comment owes begins at 70. To the second a comment comes at 50 too; it reaches its limit at 60, while its attempt is still heard of, and its card is handed on at 61. On the third an ask is put at 45, and the tag `night` comes to hold it at 55, which stops its turn; the turn ends at 60, and the tag is taken off at 70. Each is asked about after each line, an hour after noon.
///
/// Expected behavior:
/// - each is at work since its claim, whatever is said to it;
/// - an agent is called for the first since its turn ended, and its next turn is in line since it began;
/// - the second owes its handing on since its turn ended, and since that handing on it waits for its last agent to be gone;
/// - the third has to stop since the tag was put on, is held by it since the turn ended, and an agent is called for it since the tag was taken off.
#[test]
fn what_came_while_a_turn_ran_is_told_since_the_turn_ended() {
    let (page, engine) = (Via::Page, Via::Engine);
    let comment = || sample("comment.added");
    let ends = |how| ended(1, 1, how);
    let next = begun(2, 1, Kind::Build, Occasion::News);
    let handed_on = sample("card.handed_on");
    let asks: Then = |card| asking(card, &[21], &[]);
    let night: Then = |card| holding(card, &["night"]);
    let none: Then = |card| holding(card, &[]);
    let calling = Some(StateCode::Calling);
    let in_line = Some(StateCode::InLine);
    let owed = Some(StateCode::NextStepOwed);
    let last = Some(StateCode::LastNotGone);
    let stops = Some(StateCode::Stopping);
    let held = Some(StateCode::HeldByTag);
    let builds: [Vec<Comes>; 3] = [
        vec![
            (50, page, comment(), the_same, None),
            (60, engine, ends(Ending::Completed), gone, calling),
            (70, engine, next, offered_next, in_line),
        ],
        vec![
            (50, page, comment(), the_same, None),
            (60, engine, ends(Ending::OverDeadline), the_same, owed),
            (61, engine, handed_on, the_same, last),
        ],
        vec![
            (45, Via::Turn, asked(21), asks, None),
            (55, page, tagged("night"), night, stops),
            (60, engine, ends(Ending::Stopped), gone, held),
            (70, page, untagged("night"), none, calling),
        ],
    ];

    for comes in builds {
        let (told, ruled) = told_along(at_work(), comes);
        assert_eq!(told, ruled);
    }
}

/// The taking off of a tag by which nobody accepts a card is counted for what that tag kept from being told, and a card that has its yes is told so only while no such tag stands on it.
///
/// Scenario: a card in intake that was looked at, under a policy whose tags `frozen` and `shut` say that nobody accepts it. `frozen` is put on it 40 seconds after noon, and `shut` at 45; `frozen` is taken off at 50. A person takes the card at 55, accepts it at 60, and hands it back at 65; an agent looks at it from 70 to 80; `shut` is taken off at 85, and `frozen` put on again at 90. The card is asked about after each line, an hour after noon.
///
/// Expected behavior:
/// - it waits for its yes since its first line; nobody accepts it since `frozen` was put on, which `shut` does not change, and then, by `shut`, since `frozen` was taken off;
/// - it is taken since 55, which its yes does not change; an agent is called for it since it was handed back, and its turn is in line since it began;
/// - with its yes and `shut`, nothing new has come, since that look ended; with no such tag, it has its yes, since `shut` was taken off; and with `frozen`, nothing new has come, since that was put on.
#[test]
fn a_tag_that_bars_the_yes_is_counted_once_it_is_off() {
    let log = over(Kind::Investigate, Ending::Completed);
    let mut card = Card::new(log, Role::Intake).undecided();
    card.detail.bars = tags(&["frozen", "shut"]);
    let awaits = (StateCode::AwaitsYes, line(10, 1));
    let (page, engine) = (Via::Page, Via::Engine);
    let frozen: Then = |card| card.detail.barred_by = tags(&["frozen"]).pop();
    let shut: Then = |card| card.detail.barred_by = tags(&["shut"]).pop();
    let none: Then = |card| card.detail.barred_by = None;
    let yes: Then = |card| card.situation.decided = Decided::Yes;
    let looks = begun(2, 1, Kind::Investigate, Occasion::News);
    let looked = ended(2, 1, Ending::Completed);
    let nobody = Some(StateCode::NobodyAccepts);
    let taken = Some(StateCode::Taken);
    let calling = Some(StateCode::Calling);
    let in_line = Some(StateCode::InLine);
    let new = Some(StateCode::NothingNew);
    let has = Some(StateCode::HasItsYes);

    let (told, ruled) = told_along(
        (card, awaits),
        vec![
            (40, page, tagged("frozen"), frozen, nobody),
            (45, page, tagged("shut"), the_same, None),
            (50, page, untagged("frozen"), shut, nobody),
            (55, page, sample("card.taken"), take, taken),
            (60, page, sample("card.accepted"), yes, None),
            (65, page, sample("card.handed_back"), hand_back, calling),
            (70, engine, looks, offered_next, in_line),
            (80, engine, looked, gone, new),
            (85, page, untagged("shut"), none, has),
            (90, page, tagged("frozen"), frozen, new),
        ],
    );

    assert_eq!(told, ruled);
}
