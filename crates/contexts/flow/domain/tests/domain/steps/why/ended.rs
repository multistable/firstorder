// SPDX-License-Identifier: Apache-2.0
//! Since when a card is as it is told, as its lines (of the log) come one by one: what is told changes only at the line that it is then told since, whether that line brought it or ended what was told before it.

use firstorder_flow_domain::{Attempt, KeptAttempt};
use wire::Open;
use wire::access::Kind;
use wire::board::{Addressee, AskId, ConsultId, Grounds, Holder, Role, TagId, Via, Why as Code};
use wire::flow::{Ending, Occasion, Since, StateCode};
use wire::log::Event;

use super::{Card, NOW, asked, building, going, heard, line, over, tagged, time, untagged};
use crate::fixtures::{at, begun, claimed, ended, kept, moved, person, platform, sample, stopping};

/// What is told of a card: its code, and since when.
pub(super) type Told = (StateCode, Since);

/// What the board and the store tell of a card from a line (of the log) on.
pub(super) type Then = fn(&mut Card);

/// One line (of the log) that comes to a card: how many seconds after noon, through which door, what it says, what is so from then on, and the code that is told of the card then, or none where the line changes nothing of what is told.
pub(super) type Comes = (u32, Via, Event, Then, Option<StateCode>);

/// Returns what is told of `card`, a card of three lines (of the log) that is told as `first` says, after each of `comes`, and beside it what the rule gives: the code that is written beside each line, since that line, or what was told before it.
pub(super) fn told_along(
    (mut card, first): (Card, Told),
    comes: Vec<Comes>,
) -> (Vec<Told>, Vec<Told>) {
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
pub(super) fn tags(ids: &[&str]) -> Vec<TagId> {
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
pub(super) fn asking(card: &mut Card, open: &[u128], settled: &[u128]) {
    let ask = |id: &u128| (AskId::numbered(*id), Addressee::Engineer.into());
    card.detail.asks = open.iter().map(ask).collect();
    card.detail.settled = settled.iter().map(|id| AskId::numbered(*id)).collect();
}

/// Has nothing of the board's and the store's change.
pub(super) const fn the_same(_: &mut Card) {}

/// Has a person hold `card`.
pub(super) fn take(card: &mut Card) {
    card.situation.holder = Open::Known(person());
}

/// Has the program hold `card`.
pub(super) fn hand_back(card: &mut Card) {
    card.situation.holder = Open::Known(Holder::Program);
}

/// Has the store keep no attempt of `card`.
pub(super) fn gone(card: &mut Card) {
    card.unlogged.kept = Vec::new();
}

/// Has the store keep the first attempt of the second turn of `card`, offered.
pub(super) fn offered_next(card: &mut Card) {
    card.unlogged.kept = vec![kept(2, 1, Attempt::Offered)];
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

/// Has `card` stand in awaiting sign-off.
fn to_signoff(card: &mut Card) {
    card.situation.role = Role::AwaitingSignoff.into();
}

/// Has `card` stand in working, open.
fn to_working(card: &mut Card) {
    card.situation.role = Role::Working.into();
    card.situation.closed = false;
}

/// Returns the lines by which an engineer moves a card from working into awaiting sign-off, `s` seconds after noon, and back ten seconds later, when an agent is called for it again.
fn there_and_back(s: u32) -> [Comes; 2] {
    let into = moved(Role::Working, Role::AwaitingSignoff, Grounds::Own);
    let back = moved(Role::AwaitingSignoff, Role::Working, Grounds::Own);
    let signs = Some(StateCode::AwaitsSignoff);
    let calling = Some(StateCode::Calling);
    [
        (s, Via::Page, into, to_signoff, signs),
        (s + 10, Via::Page, back, to_working, calling),
    ]
}

/// Returns a built card in working whose organisation was paused 15 seconds after noon, and what is told of it.
fn built_in_a_pause() -> (Card, Told) {
    let (mut card, told) = built();
    card.situation.organisation_paused = line(15, 2).line;
    card.unlogged.paused_since = Some(line(15, 2));
    (card, told)
}

/// Returns a built card in working in an organisation with no pool, and what is told of it.
fn built_with_no_pool() -> (Card, Told) {
    let (mut card, told) = built();
    card.unlogged.pool = None;
    (card, told)
}

/// A turn that a card owes for news is owed since the card entered the column that lets it be owed, where that came after the news: until then no comment brought an agent, and another state was told. News that gathers does so since then too.
///
/// Scenario: a built card, which has its yes, is moved into awaiting sign-off, commented on, and moved out of it by an engineer: by an engineer's move at 50 seconds after noon, a comment at 60 and a move back into working fifty minutes after noon; the same, but moved on into landing; the same, but moved there by the platform; the first once more in an organisation that was paused before all of this, and in one with no pool; and the first with its three lines in the last 20 seconds before the card is asked about. Each is asked about after each line, an hour after noon.
///
/// Expected behavior:
/// - each awaits its sign-off since it was moved there, which the comment does not change;
/// - once it is moved out of that column, and since that move alone, an agent is called for the first three, the organisation is paused for the fourth, and it has no place where agents run for the fifth;
/// - the news of the last gathers since that move.
#[test]
fn a_turn_owed_for_news_is_owed_since_the_card_entered_its_column() {
    let own = || moved(Role::Working, Role::AwaitingSignoff, Grounds::Own);
    let needed = platform(Role::Working, Role::AwaitingSignoff, Code::SignoffNeeded);
    let to_landing: Then = |card| card.situation.role = Role::Landing.into();
    let working = || (Role::Working, to_working as Then);
    let early = [50, 60, 3_000];
    let late = [3_580, 3_585, 3_595];
    let (page, engine) = (Via::Page, Via::Engine);

    let cases = [
        (built(), early, (page, own()), working(), StateCode::Calling),
        (
            built(),
            early,
            (page, own()),
            (Role::Landing, to_landing),
            StateCode::Calling,
        ),
        (
            built(),
            early,
            (engine, needed),
            working(),
            StateCode::Calling,
        ),
        (
            built_in_a_pause(),
            early,
            (page, own()),
            working(),
            StateCode::OrganisationPaused,
        ),
        (
            built_with_no_pool(),
            early,
            (page, own()),
            working(),
            StateCode::NowhereToRun,
        ),
        (
            built(),
            late,
            (page, own()),
            working(),
            StateCode::Gathering,
        ),
    ];
    let along = |(start, seconds, (via, into), (role, then), code)| {
        let [there, said, out]: [u32; 3] = seconds;
        let signs = Some(StateCode::AwaitsSignoff);
        let leaves = moved(Role::AwaitingSignoff, role, Grounds::Own);
        let comes: Vec<Comes> = vec![
            (there, via, into, to_signoff, signs),
            (said, page, sample("comment.added"), the_same, None),
            (out, page, leaves, then, Some(code)),
        ];
        told_along(start, comes)
    };
    let (told, ruled): (Vec<_>, Vec<_>) = cases.into_iter().map(along).unzip();

    assert_eq!(told, ruled);
}

/// A turn that a card owes for its opening again, or for a consult that went unanswered, is owed since the card entered its column again, where it left the column and came back; and so is the one that is owed once a card that has its yes is moved on as `card why` offers.
///
/// Scenario: a built card is closed 40 seconds after noon and opened again at 50, and is moved into awaiting sign-off at 60 and back into working at 70. A build asks an investigation a question, and ends at 30; the investigation begins at 40, ends at 50, and is said at 51 to have answered nothing; its card is moved as the first. A built card is moved back at 60 to wait for a yes, which it has; an agent looks at it from 80 to 90, and the card is moved into working at 100. Each is asked about after each line, an hour after noon.
///
/// Expected behavior:
/// - an agent is called for the first since it was opened again, and for the second since its consult went unanswered; each then awaits its sign-off; and an agent is called for each again since it was moved back;
/// - the third has its yes since that look ended, and an agent is called for it since it was moved into working.
#[test]
fn a_turn_owed_for_no_news_is_owed_since_the_card_entered_its_column() {
    let (page, engine) = (Via::Page, Via::Engine);
    let close: Then = |card| {
        card.situation.role = Role::Done.into();
        card.situation.closed = true;
    };
    let waits: Then = |card| card.situation.role = Role::WaitingForYes.into();
    let asks: Then = |card| {
        gone(card);
        card.situation.consult = Some(ConsultId::numbered(70));
    };
    let settled: Then = |card| card.situation.consult = None;
    let calling = Some(StateCode::Calling);
    let in_line = Some(StateCode::InLine);
    let closed = Some(StateCode::Closed);
    let owed = Some(StateCode::NextStepOwed);
    let has = Some(StateCode::HasItsYes);
    let looks = |occasion| begun(2, 2, Kind::Investigate, occasion);
    let done = |n| ended(n, 1, Ending::Completed);
    let asked = going(Kind::Build).by(Via::Turn, 25, sample("consult.asked"));
    let asking = Card::new(asked, Role::Working).keeping(heard(NOW - 10));
    let asking = (asking, (StateCode::AtWork, time(NOW - 10)));
    let back = moved(Role::Working, Role::WaitingForYes, Grounds::Own);
    let onward = moved(Role::WaitingForYes, Role::Working, Grounds::Own);

    let mut reopened = vec![
        (40, page, sample("card.closed"), close, closed),
        (
            50,
            page,
            sample("card.reopened"),
            to_working as Then,
            calling,
        ),
    ];
    reopened.extend(there_and_back(60));
    let mut unanswered = vec![
        (30, engine, done(1), asks, calling),
        (
            40,
            engine,
            looks(Occasion::Consulted),
            offered_next as Then,
            in_line,
        ),
        (50, engine, done(2), gone, owed),
        (51, engine, sample("consult.unanswered"), settled, calling),
    ];
    unanswered.extend(there_and_back(60));
    let moved_on = vec![
        (60, page, back, waits, calling),
        (
            80,
            engine,
            looks(Occasion::First),
            offered_next as Then,
            in_line,
        ),
        (90, engine, done(2), gone, has),
        (100, Via::Laptop, onward, to_working, calling),
    ];

    let cases = [
        (built(), reopened),
        (asking, unanswered),
        (built(), moved_on),
    ];
    let along = cases.map(|(start, comes)| told_along(start, comes));
    let (told, ruled): (Vec<_>, Vec<_>) = along.into_iter().unzip();

    assert_eq!(told, ruled);
}

/// A turn that a stop ended is owed again at once, for its own occasion, so that what is said on its card after it moves no time: nothing of what is told rests on it.
///
/// Scenario: a built card is commented on 40 seconds after noon; the turn for that begins at 50, and a pool claims it at 55. Its organisation is paused at 60, by a line that its log numbers among the card's own; the turn is asked to stop at 65, and ends at 70, stopped. Fifty minutes after noon somebody comments again. In a second case the tag `night` stops the turn in place of the pause, and is taken off at 80. The card is asked about after each line, an hour after noon.
///
/// Expected behavior:
/// - an agent is called since the first comment; the turn is in line, and then at work; and it has to stop, since the pause, or the tag, and then since it was asked to;
/// - its organisation is paused, since the turn ended, and the later comment does not change it;
/// - in the second case it is held by the tag since the turn ended, and an agent is called since the tag was taken off, which the later comment does not change either.
#[test]
fn a_turn_that_a_stop_ended_is_owed_since_its_end_whatever_is_said_after() {
    let (page, engine) = (Via::Page, Via::Engine);
    let comment = |s, code| (s, page, sample("comment.added"), the_same as Then, code);
    let pause: Then = |card| {
        card.situation.organisation_paused = line(60, 7).line;
        card.unlogged.paused_since = Some(line(60, 7));
    };
    let claims: Then = |card| {
        card.unlogged.kept = vec![KeptAttempt {
            heard: Some(at(NOW - 10)),
            ..kept(2, 1, Attempt::Claimed)
        }];
    };
    let night: Then = |card| holding(card, &["night"]);
    let none: Then = |card| holding(card, &[]);
    let next = || begun(2, 1, Kind::Build, Occasion::News);
    let stopped = || ended(2, 1, Ending::Stopped);
    let calling = Some(StateCode::Calling);
    let in_line = Some(StateCode::InLine);
    let works = Some(StateCode::AtWork);
    let stops = Some(StateCode::Stopping);
    let paused = Some(StateCode::OrganisationPaused);
    let held = Some(StateCode::HeldByTag);
    let begins = || {
        vec![
            comment(40, calling),
            (50, engine, next(), offered_next, in_line),
            (55, engine, claimed(2, 1), claims, works),
        ]
    };

    let mut by_a_pause = begins();
    by_a_pause.extend([
        (60, page, sample("org.paused"), pause, stops),
        (65, engine, stopping(2, 1), the_same, stops),
        (70, engine, stopped(), gone, paused),
        comment(3_000, None),
    ]);
    let mut by_a_tag = begins();
    by_a_tag.extend([
        (60, page, tagged("night"), night, stops),
        (65, engine, stopping(2, 1), the_same, stops),
        (70, engine, stopped(), gone, held),
        (80, page, untagged("night"), none, calling),
        comment(3_000, None),
    ]);
    let along = [by_a_pause, by_a_tag].map(|comes| told_along(built(), comes));
    let (told, ruled): (Vec<_>, Vec<_>) = along.into_iter().unzip();

    assert_eq!(told, ruled);
}
