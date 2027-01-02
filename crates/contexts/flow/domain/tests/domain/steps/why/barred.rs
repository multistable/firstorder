// SPDX-License-Identifier: Apache-2.0
//! What is told of a card by the tags on it that say that nobody accepts it, and since when: as one of them is put on it or taken off, whether its sentence names that tag or none.

use firstorder_flow_domain::Decided;
use wire::access::Kind;
use wire::board::{Role, Via};
use wire::flow::{Ending, Occasion, StateCode};

use super::ended::{Then, gone, hand_back, offered_next, tags, take, the_same, told_along};
use super::{Card, line, over, tagged, untagged};
use crate::fixtures::{begun, ended, sample};

/// Returns a card in intake that an agent looked at, under a policy whose tags `frozen` and `shut` say that nobody accepts a card.
fn looked_at() -> Card {
    let log = over(Kind::Investigate, Ending::Completed);
    let mut card = Card::new(log, Role::Intake);
    card.detail.bars = tags(&["frozen", "shut"]);
    card
}

/// Has the tag `frozen` be the first of those on `card` that say that nobody accepts it.
fn by_frozen(card: &mut Card) {
    card.detail.barred_by = tags(&["frozen"]).pop();
}

/// Has the tag `shut` be the first of those on `card` that say that nobody accepts it.
fn by_shut(card: &mut Card) {
    card.detail.barred_by = tags(&["shut"]).pop();
}

/// Has no tag on `card` say that nobody accepts it.
fn by_none(card: &mut Card) {
    card.detail.barred_by = None;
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
    let card = looked_at().undecided();
    let awaits = (StateCode::AwaitsYes, line(10, 1));
    let (page, engine) = (Via::Page, Via::Engine);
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
            (40, page, tagged("frozen"), by_frozen, nobody),
            (45, page, tagged("shut"), the_same, None),
            (50, page, untagged("frozen"), by_shut, nobody),
            (55, page, sample("card.taken"), take, taken),
            (60, page, sample("card.accepted"), yes, None),
            (65, page, sample("card.handed_back"), hand_back, calling),
            (70, engine, looks, offered_next, in_line),
            (80, engine, looked, gone, new),
            (85, page, untagged("shut"), by_none, has),
            (90, page, tagged("frozen"), by_frozen, new),
        ],
    );

    assert_eq!(told, ruled);
}

/// Of a card that has its yes and that a tag keeps from being told so, the sentence names no tag, so it is told since the first of the lines that put on it such a tag which still stands: one more such tag changes nothing of it, nor does the taking off of that one.
///
/// Scenario: a card in intake that was looked at, with its yes, under a policy whose tags `frozen` and `shut` say that nobody accepts it. `shut` is put on it 70 seconds after noon, and `frozen` at 80, which comes first by its id; `frozen` is taken off at 90, and `shut` at 100. In a second case `shut`, which was put on first, is taken off at 90, while `frozen` stands. The card is asked about after each line, an hour after noon.
///
/// Expected behavior:
/// - it has its yes since that look ended; nothing new has come since `shut` was put on, which `frozen` does not change, put on or taken off; and it has its yes again since `shut` was taken off;
/// - in the second case nothing new has come since `frozen` was put on, the first such tag that still stands, and not since `shut` was taken off.
#[test]
fn a_second_tag_that_bars_a_yes_moves_no_time_of_a_card_that_has_one() {
    let page = Via::Page;
    let (on, off) = (tagged, untagged);
    let new = Some(StateCode::NothingNew);
    let has = Some(StateCode::HasItsYes);
    let first = (StateCode::HasItsYes, line(30, 3));

    let (told, ruled) = told_along(
        (looked_at(), first),
        vec![
            (70, page, on("shut"), by_shut, new),
            (80, page, on("frozen"), by_frozen, None),
            (90, page, off("frozen"), by_shut, None),
            (100, page, off("shut"), by_none, has),
        ],
    );
    assert_eq!(told, ruled);

    let mut card = looked_at();
    card.log = (card.log.person(70, on("shut")))
        .person(80, on("frozen"))
        .person(90, off("shut"));
    by_frozen(&mut card);
    let why = card.why().unwrap();
    assert_eq!(
        (why.state.code(), why.since),
        (StateCode::NothingNew, line(80, 5))
    );
}
