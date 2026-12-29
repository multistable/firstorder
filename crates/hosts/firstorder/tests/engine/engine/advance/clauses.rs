// SPDX-License-Identifier: Apache-2.0
//! The clauses of the advance's law that read the card as the board gives it: a retired run, a line of a newer program's, a board that the policy no longer states, a hand-on, a hold of turns, a yes and the gate, and a card that the board reads closed in an open role; and the policy that judges an advance and the platform's command that it sends, the one that the advance's unit reads as the last kept, though it was kept after the engine's value was built, or after the engine read the policy.

use std::collections::{BTreeMap, VecDeque};
use std::num::{NonZeroU16, NonZeroU32};
use std::sync::Mutex;

use board_ports::Line;
use board_ports::suite::{Twist, Twisted};
use flow_application::{
    Advanced, Failure, InOrganisation as _, LeaseNumber, Reading, Turned, advance,
};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{
    CardClosed, CardDeclined, CardId, CardMoved, Grounds, PolicyNumber, Role, TagAdded, TagName,
    Why,
};
use wire::flow::{CardHandedOn, Ending, TurnNumber};
use wire::log::Event;

use super::super::{Both, line};
use super::{UNREAD, accepted, investigation, left_first, left_investigation, platform, unheld};
use crate::policy::{policy, typed};

/// Returns a person's move of `card` from intake into working, by their own right.
fn into_working(card: CardId) -> Line {
    line(
        card,
        Event::CardMoved(CardMoved {
            from: Open::Known(Role::Intake),
            to: Open::Known(Role::Working),
            grounds: Grounds::Own,
        }),
    )
}

/// Returns the files of the tests' policy, but that its one board is `ot`, and not the board of the tests' cards.
fn elsewhere() -> BTreeMap<String, String> {
    let mut files = policy();
    let board = files["board.toml"].replace(
        "id = \"fo\"\nprefix = \"FO\"",
        "id = \"ot\"\nprefix = \"OT\"",
    );
    files.insert("board.toml".to_owned(), board);
    files
}

/// A closed card that owes nothing is retired, and due at no time, after the move that closed it made it due.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s, and declined at 6 s, before any turn acted on it; the engine advances it at 10 s, follows the log at 12 s, and advances it again at 13 s.
///
/// Expected behavior:
/// - the first advance moves the card into dropped, for `declined`;
/// - the follow makes the card due, by its move's line;
/// - the second advance retires the card's run, since the card is closed and owes no telling, and the card is due at no time.
#[tokio::test]
async fn a_closed_card_that_owes_nothing_is_retired_and_due_at_no_time() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    let declined = CardDeclined {
        brief_revision: None,
        cites: None,
        reason: "Not ours.".to_owned(),
    };
    both.written(6, &[line(made, Event::CardDeclined(declined))])
        .await;

    let moved = both.advance(10, lease, made, &UNREAD).await.unwrap();
    both.follow(12, lease, 10).await;
    let due = both.due(12).await;
    let retired = both.advance(13, lease, made, &UNREAD).await.unwrap();

    assert_eq!(
        moved,
        Advanced::Moved {
            to: Role::Dropped,
            why: Why::Declined
        }
    );
    assert_eq!(due, [made]);
    assert_eq!(retired, Advanced::Retired);
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// The engine fills a card's situation with whether it is closed as the board reads the card, and not from its role: a close in a way that the program does not know leaves the card in its role, closed, and its run is retired as a closed card's.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s; a person moves it into working at 6 s, and closes it at 7 s in a way that a newer program knows and this one does not; the engine advances it at 10 s.
///
/// Expected behavior:
/// - the board reads the card in working, and closed;
/// - the advance retires the card's run, since the card is closed and owes no telling, and the card is due at no time.
#[tokio::test]
async fn a_card_that_the_board_reads_closed_in_an_open_role_is_retired() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    let closed = CardClosed {
        how: Open::Unknown(json!("newer")),
        words: None,
    };
    both.written(6, &[into_working(made)]).await;
    both.written(7, &[line(made, Event::CardClosed(closed))])
        .await;

    let read = both.read(made).await;
    let advanced = both.advance(10, lease, made, &UNREAD).await.unwrap();

    assert_eq!(read.role, Open::Known(Role::Working));
    assert!(read.closed.is_some(), "{read:?}");
    assert_eq!(advanced, Advanced::Retired);
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// A card that holds a line of a newer program's is left alone: answered with the line's kind and shape, written nothing, and due at no time, after it was due.
///
/// Scenario: an engine claims a lease at 0 s; a card is created at 5 s; the engine follows the log at 8 s, and advances the card at 10 s through the board's store twisted so that its lock reads a line of the kind `card.weighed` in the shape 1 on the card, as a newer program writes one.
///
/// Expected behavior:
/// - before the advance, the card is due by 8 s;
/// - the advance answers that the card holds a newer line, of the kind `card.weighed` in the shape 1;
/// - the card keeps its one line, and is due at no time.
#[tokio::test]
async fn a_card_that_holds_a_newer_programs_line_is_left_alone_and_due_at_no_time() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.follow(8, lease, 10).await;
    let due = both.due(8).await;
    let newer = Twisted::new(both.board(10), Twist::Newer);

    let advanced = advance_on(&both, newer, lease, made).await;

    assert_eq!(due, [made]);
    assert_eq!(
        advanced,
        Ok(Advanced::Newer {
            kind: "card.weighed".to_owned(),
            v: NonZeroU16::MIN,
        })
    );
    assert_eq!(both.read(made).await.revision.get(), 1);
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// A card whose board the policy in force no longer states is left alone, answered so, and due at no time, after it was due.
///
/// Scenario: an engine claims a lease at 0 s; a card is created at 5 s; the engine follows the log at 8 s; a policy that states another board, and not the card's, is kept at 9 s; the engine advances the card at 10 s.
///
/// Expected behavior:
/// - before the advance, the card is due by 8 s;
/// - the advance answers that the card is unjudged, and the card stays as it was, due at no time.
#[tokio::test]
async fn a_card_whose_board_the_policy_no_longer_states_is_unjudged_and_due_at_no_time() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.follow(8, lease, 10).await;
    let due = both.due(8).await;
    both.keep(&elsewhere()).await;

    let advanced = both.advance(10, lease, made, &UNREAD).await.unwrap();

    assert_eq!(due, [made]);
    assert_eq!(advanced, Advanced::Unjudged);
    assert_eq!(both.read(made).await.revision.get(), 1);
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// A card whose turn ended lost is handed on once: by a line that says why, and by the platform's move to a person where the board offers it.
///
/// Scenario: an engine claims a lease at 0 s; two cards that the program holds are created in intake at 5 s, and a person moves the second into working at 6 s; the program's investigation of each starts and ends lost at 7 s; the engine follows the log at 8 s, and advances each at 10 s and again at 11 s.
///
/// Expected behavior:
/// - each card's first advance hands it on, as the end of turn 1 owes;
/// - the first card gains the line `card.handed_on` alone, which says that its turn was lost; the second gains the same line, and then the platform's move from working to needing a person;
/// - each second advance waits for a line (of the log), and writes none;
/// - each card was due by 8 s, and is due at no time after each of its advances.
#[tokio::test]
async fn a_lost_turns_card_is_handed_on_once_and_moves_where_the_board_offers_it() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let cards = both.created(5, 2).await;
    both.written(6, &[into_working(cards[1])]).await;
    for card in &cards {
        both.written(7, &investigation(*card, Ending::Lost)).await;
    }
    both.follow(8, lease, 10).await;
    let due = both.due(8).await;

    let (mut answers, mut kept) = (Vec::new(), Vec::new());
    let mut wrote = Vec::new();
    for card in &cards {
        let before = both.entries(*card).await.len();
        for seconds in [10, 11] {
            answers.push(both.advance_unread(seconds, lease, *card).await);
            kept.push(both.failing(lease, *card).await.1);
        }
        let entries = both.entries(*card).await.into_iter().skip(before);
        wrote.push(entries.map(|entry| entry.event).collect::<Vec<_>>());
    }
    both.remove().await;

    let handed_on = Advanced::Turned(Turned::HandedOn(TurnNumber::FIRST));
    let waits = Advanced::Waits { until: None };
    assert_eq!(
        answers,
        [handed_on.clone(), waits.clone(), handed_on, waits]
    );
    let line = Event::CardHandedOn(CardHandedOn {
        reason: "The card's last turn was lost: its attempts failed too many times.".to_owned(),
    });
    let moved = Event::CardMoved(CardMoved {
        from: Open::Known(Role::Working),
        to: Open::Known(Role::NeedsPerson),
        grounds: Grounds::Platform(Why::HandedOn.into()),
    });
    assert_eq!(wrote, [vec![line.clone()], vec![line, moved]]);
    assert_eq!((due, kept), (cards, vec![None; 4]));
}

/// A card that carries a tag whose hold stops turns waits for a line (of the log), at no time, where it would otherwise begin a turn.
///
/// Scenario: an engine claims a lease at 0 s; two cards that the program holds are created in intake at 5 s, and one of them is tagged `paused`, whose hold is of turns, at 6 s; the engine follows the log at 8 s, and advances both at 10 s.
///
/// Expected behavior:
/// - the tagged card waits, for no time, and is due at no time;
/// - the other's investigation is left, since the organisation has no pool.
#[tokio::test]
async fn a_card_under_a_hold_of_turns_waits_at_no_time() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [paused, free] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    let tag = TagAdded {
        name: TagName::try_from("paused".to_owned()).unwrap(),
        plain: false,
    };
    both.written(6, &[line(paused, Event::TagAdded(tag))]).await;
    both.follow(8, lease, 10).await;

    let waits = both.advance(10, lease, paused, &UNREAD).await.unwrap();
    let begins = both.advance(10, lease, free, &UNREAD).await.unwrap();

    assert_eq!(waits, Advanced::Waits { until: None });
    assert_eq!(begins, left_investigation());
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// A card's yes, and its word on the gate, each change its step as the board reads them.
///
/// Scenario: an engine claims a lease at 0 s; two cards of the type `feature`, which the program holds, are created in intake at 5 s; one is accepted at 6 s; a person moves both into working at 7 s. The engine advances each at 10 s under three policies, each kept in turn as the last: one that gates `feature`, one that does not, and one that states no type.
///
/// Expected behavior:
/// - where `feature` is gated, the card with the yes begins a build, and the one without waits for a line (of the log);
/// - where it is not gated, both begin an investigation, in working;
/// - where no type is stated, the card with the yes begins a build, and the one without waits, as where it is gated.
#[tokio::test]
async fn a_yes_and_the_gate_each_change_the_step() {
    let mut both = Both::create().await;
    let gated = typed("{ feature = { gated = true } }");
    let ungated = typed("{ feature = { gated = false } }");
    let untyped = policy();
    let lease = both.hold(0, None).await.unwrap().number;
    let [yes, awaited] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    both.written(6, &[accepted(yes)]).await;
    both.written(7, &[into_working(yes), into_working(awaited)])
        .await;
    let mut answers = Vec::new();

    for files in [&gated, &ungated, &untyped] {
        both.keep(files).await;
        for card in [yes, awaited] {
            answers.push(both.advance(10, lease, card, &UNREAD).await.unwrap());
        }
    }

    let build = left_first(Kind::Build);
    let waits = Advanced::Waits { until: None };
    let investigation = left_investigation();
    assert_eq!(
        answers,
        [
            build.clone(),
            waits.clone(),
            investigation.clone(),
            investigation,
            build,
            waits,
        ]
    );
    both.remove().await;
}

/// The engine judges each advance by the policy that the store kept last: one kept after the engine's value was built judges its next advance, with no restart.
///
/// Scenario: the store keeps a policy whose tag `paused` holds nothing; an engine claims a lease at 0 s, and its value is built, its units at 10 s; a card that the program holds is created in intake at 5 s, and tagged `paused` at 6 s. The engine's value advances the card; the store then keeps a policy whose tag `paused` holds turns, and the same value advances the card again.
///
/// Expected behavior:
/// - the first advance leaves the card's investigation, since the organisation has no pool;
/// - the second waits, for no time, under the hold of turns that the later policy gives the tag.
#[tokio::test]
async fn a_policy_kept_after_the_engine_was_built_judges_its_next_advance() {
    let mut both = Both::create().await;
    both.keep(&unheld()).await;
    let lease = both.hold(0, None).await.unwrap().number;
    let engine = both.parts(both.board(10));
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    let tag = TagAdded {
        name: TagName::try_from("paused".to_owned()).unwrap(),
        plain: false,
    };
    both.written(6, &[line(made, Event::TagAdded(tag))]).await;
    let unread = Reading::Unread { until: None };

    let before = engine.advance(lease, made, &unread).await.unwrap();
    both.keep(&policy()).await;
    let after = engine.advance(lease, made, &unread).await.unwrap();

    assert_eq!(before, left_investigation());
    assert_eq!(after, Advanced::Waits { until: None });
    both.remove().await;
}

/// The platform's command that the engine sends is judged by the policy that the store kept last: one kept after the engine's value was built and had advanced a card judges the next move that it sends, whose line carries that policy's number.
///
/// Scenario: an engine claims a lease at 0 s, and its value is built, its units at 10 s; two cards that the program holds are created in intake at 5 s, and a person accepts the second at 6 s. The engine's value advances the first card; the store then keeps another policy, and the same value advances the second card.
///
/// Expected behavior:
/// - the first advance leaves the first card's investigation, since the organisation has no pool;
/// - the second moves the second card into waiting to start, for `accepted`, by the platform's line, which carries the number of the policy kept after the first advance.
#[tokio::test]
async fn a_policy_kept_after_the_engine_advanced_judges_the_next_move_that_it_sends() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let engine = both.parts(both.board(10));
    let [first, yes] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    both.written(6, &[accepted(yes)]).await;
    let unread = Reading::Unread { until: None };

    let before = engine.advance(lease, first, &unread).await.unwrap();
    let later = both.keep(&unheld()).await;
    let moved = engine.advance(lease, yes, &unread).await.unwrap();
    let entries = both.entries(yes).await;

    assert_eq!(before, left_investigation());
    assert_eq!(
        moved,
        Advanced::Moved {
            to: Role::WaitingToStart,
            why: Why::Accepted
        }
    );
    let last = entries.last().unwrap();
    assert_eq!((last.actor, last.policy), (platform(), later));
    both.remove().await;
}

/// The engine advances by the policy that its unit reads as the last kept: a policy kept between the engine's read of the policy and the unit that acts judges the advance, and the platform's line carries its number.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s, and a person accepts it at 6 s. The engine advances the card at 10 s through the board's store twisted so that a second policy is kept right after the engine's first read of the policy.
///
/// Expected behavior:
/// - the card moves into waiting to start, for `accepted`;
/// - the move's line is the platform's, and carries the number of the second policy, 2.
#[tokio::test]
async fn a_policy_kept_between_the_engines_read_and_its_unit_judges_the_advance() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[accepted(made)]).await;
    let late = Twisted::new(
        both.board(10),
        Twist::KeptAfterThePolicy(Mutex::new(VecDeque::from([Some(unheld())]))),
    );

    let advanced = advance_on(&both, late, lease, made).await;
    let entries = both.entries(made).await;

    assert_eq!(
        advanced,
        Ok(Advanced::Moved {
            to: Role::WaitingToStart,
            why: Why::Accepted
        })
    );
    let last = entries.last().unwrap();
    assert_eq!((last.actor, last.policy), (platform(), numbered(2)));
    both.remove().await;
}

/// An advance overtaken twice by a kept policy acts by neither, keeps nothing, and answers so: the card stays due, and the next advance acts by the policy kept last.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s, and a person accepts it at 6 s; the engine follows the log at 8 s. The engine advances the card at 10 s through the board's store twisted so that a second policy, the first's files again, is kept right after the engine's first read of the policy, and a third, with no hold, right after its second read; then it advances the card again at 11 s, through the store as it is.
///
/// Expected behavior:
/// - the first advance answers that it was overtaken, the card keeps the lines that it held, and it is still due by 8 s;
/// - the second moves the card into waiting to start, for `accepted`, by the platform's line, which carries the number of the third policy, 3.
#[tokio::test]
async fn an_advance_overtaken_twice_by_a_kept_policy_keeps_nothing_and_the_card_stays_due() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[accepted(made)]).await;
    both.follow(8, lease, 10).await;
    let late = Twisted::new(
        both.board(10),
        Twist::KeptAfterThePolicy(Mutex::new(VecDeque::from([
            Some(policy()),
            None,
            Some(unheld()),
        ]))),
    );
    let before = both.entries(made).await;

    let overtaken = advance_on(&both, late, lease, made).await;
    let kept = both.entries(made).await;
    let due = both.due(8).await;
    let moved = advance_on(&both, both.board(11), lease, made).await;
    let entries = both.entries(made).await;

    assert_eq!(overtaken, Ok(Advanced::Overtaken));
    assert_eq!(kept, before);
    assert_eq!(due, [made]);
    assert_eq!(
        moved,
        Ok(Advanced::Moved {
            to: Role::WaitingToStart,
            why: Why::Accepted
        })
    );
    let last = entries.last().unwrap();
    assert_eq!((last.actor, last.policy), (platform(), numbered(3)));
    both.remove().await;
}

/// Advances `card` for the lease numbered `lease` on `board`, the board's store of `both` as twisted, as the platform's actor, its pulls not read.
async fn advance_on<B: board_ports::Store<Unit = pg::Transaction>>(
    both: &Both,
    board: B,
    lease: LeaseNumber,
    card: CardId,
) -> Result<Advanced, Failure> {
    let unread = Reading::Unread { until: None };
    advance(&both.parts(board), lease, card, &unread).await
}

/// Returns the policy numbered `n`, the `n`th that the store kept.
fn numbered(n: u32) -> PolicyNumber {
    PolicyNumber::new(NonZeroU32::new(n).unwrap())
}
