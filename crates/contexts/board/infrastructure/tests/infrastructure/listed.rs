// SPDX-License-Identifier: Apache-2.0
//! The list of cards on Postgres, held to each clause of its port's suite that lists them, as the callers' database role; and what only Postgres shows of what a card's row keeps for a list: that a replay holds each of its columns to the card's lines, that a run of the migrations gives them to the cards that a release before kept, what becomes of them where a card holds a line that this program does not read, and that the unit that writes them waits for no unit that holds the card's board; in `plans`, by which index a long list is read; and, in `asked`, the list of asks, which reads the same rows.

mod asked;
mod plans;

use std::num::NonZeroU16;
use std::slice;

use board_ports::suite::{self, ByHand, Stores, board, card, created, created_on, organisation};
use board_ports::{Failure, Line, ListReader, Replay, Store};
use firstorder_board_infrastructure::testing::{Empty, keep_main};
use firstorder_board_infrastructure::{PostgresStore, migrate};
use pg::TestDatabase;
use wire::board::{ActorId, CardEdited, CardFilter, CardId};
use wire::log::Event;

/// A reader is listed each open card that they read, the newest first, and each role is counted over those cards alone.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_reader_is_listed_and_counted_the_open_cards_that_they_read_and_no_other() {
    let empty = Empty::create().await.unwrap();
    suite::a_reader_is_listed_and_counted_the_open_cards_that_they_read_and_no_other(&empty).await;
    empty.remove().await.unwrap();
}

/// Each filter narrows a list to the cards that it names, and the counts with it, but for the role, which narrows the page alone.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_filter_narrows_a_list_and_its_counts_but_the_role_its_page_alone() {
    let empty = Empty::create().await.unwrap();
    suite::each_filter_narrows_a_list_and_its_counts_but_the_role_its_page_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A list that is read a page at a time while cards are written tells each card once at the most.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_list_read_while_cards_are_written_tells_none_twice() {
    let empty = Empty::create().await.unwrap();
    suite::a_list_read_while_cards_are_written_tells_none_twice(&empty).await;
    empty.remove().await.unwrap();
}

/// A list tells of a card what its lines fold into, whatever text they hold.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_list_tells_what_a_cards_lines_fold_into_whatever_text_they_hold() {
    let empty = Empty::create().await.unwrap();
    suite::a_list_tells_what_a_cards_lines_fold_into_whatever_text_they_hold(&empty).await;
    empty.remove().await.unwrap();
}

/// Creates the cards 1 to `last` on `main`, which `store` keeps here too, each numbered as its id, by a line each in one unit.
async fn created_to(store: &PostgresStore, last: u8) {
    keep_main(store).await.unwrap();
    let main = board("main");
    let unit = store.begin().await.unwrap();
    let (mut unit, _) = store.lock_board(unit, &main).await.unwrap();
    let mut lines = Vec::new();
    for n in 1..=last {
        unit = store.lock(unit, card(n)).await.unwrap().0;
        lines.push(created(card(n), &main, n.into()));
    }
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store.append(unit, &lines).await.unwrap();
    store.finish(unit).await.unwrap();
}

/// Returns each card's row whole, as the text of its JSON, by its organisation and its number.
async fn rows(empty: &Empty) -> Vec<String> {
    let mut reading = empty.database().begin().await.unwrap();
    sqlx::query_scalar("SELECT to_jsonb(cards)::text FROM cards ORDER BY org, number")
        .fetch_all(reading.connection())
        .await
        .unwrap()
}

/// A replay names each card of which one column that a list reads was moved off its lines, whichever the column, and one whose columns are all gone.
///
/// Scenario: fifteen cards are created on `main`, and the log is replayed. Then, by hand, one column that a list reads is moved on each of the first eleven, another on each: which line created it, its title, its type, its role, since when it stands there, its holder, its owner, its reporter, its engineer, its tags and whether it is open; every one of them, and the asks that wait on it, is emptied on the card 12; on the card 13 the time since when it stands in its role is made one that microseconds do not count; and on the card 14 the asks that wait are moved, to say that its first line put one for nobody. The log is replayed again.
///
/// Expected behavior:
/// - the first replay finds no drift;
/// - the second names the cards 1 to 14, and not the card 15.
#[tokio::test]
async fn a_replay_finds_each_column_that_a_list_reads_and_that_was_moved_off_its_cards_lines() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    created_to(&store, 15).await;

    let kept = store.replay().await;
    empty
        .kept(
            "UPDATE cards SET created = 99 WHERE number = 1;
            UPDATE cards SET title = '\"Another title\"' WHERE number = 2;
            UPDATE cards SET type = '\"another\"' WHERE number = 3;
            UPDATE cards SET role = '\"another\"' WHERE number = 4;
            UPDATE cards SET since = since + interval '1 microsecond' WHERE number = 5;
            UPDATE cards SET holder = '{\"who\":\"another\"}' WHERE number = 6;
            UPDATE cards SET owner = '00000000-0000-0000-0000-0000000000ff' WHERE number = 7;
            UPDATE cards SET reporter = '00000000-0000-0000-0000-0000000000ff' WHERE number = 8;
            UPDATE cards SET engineer = '00000000-0000-0000-0000-0000000000ff' WHERE number = 9;
            UPDATE cards SET tags = tags || 'another'::text WHERE number = 10;
            UPDATE cards SET open = NOT open WHERE number = 11;
            UPDATE cards SET created = NULL, title = NULL, type = NULL, role = NULL,
                since = NULL, holder = NULL, owner = NULL, reporter = NULL, engineer = NULL,
                tags = NULL, open = NULL, asks = NULL WHERE number = 12;
            UPDATE cards SET since = 'infinity' WHERE number = 13;
            UPDATE cards SET asks = '[{\"line\":14,\"for\":[]}]' WHERE number = 14;",
        )
        .await
        .unwrap();
    let moved = store.replay().await;
    empty.remove().await.unwrap();

    let replayed = |drifted| {
        Ok(Replay {
            cards: 15,
            newer: 0,
            lines: 15,
            drifted,
            unread: Vec::new(),
        })
    };
    assert_eq!(kept, replayed(Vec::new()));
    assert_eq!(moved, replayed((1..=14).map(card).collect()));
}

/// An instant that microseconds do not count, in the log or in a card's row, keeps its own card from a list at the most, and fails no list and no run of the migrations.
///
/// Scenario: the cards 1 to 4 are created on `main`. By hand, the lines of the cards 1 and 4 are given the time `infinity`, and so is the time since when the card 2 stands in its role; and the row of the card 1 and that of the card 3 are emptied of what a list tells. The migrations are run, and `main` is listed whole.
///
/// Expected behavior:
/// - the run keeps what it gives, and is no failure;
/// - the list holds the card 4, whose row was written before its line was changed, and the card 3, which the run filled, and counts two;
/// - neither the card 1, whose line this program does not read, nor the card 2 is in it.
#[tokio::test]
async fn an_instant_past_what_microseconds_count_keeps_its_own_card_alone_from_a_list() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    created_to(&store, 4).await;
    empty
        .kept(
            "UPDATE events SET at = 'infinity' WHERE seq IN (1, 4);
            UPDATE cards SET since = 'infinity' WHERE number = 2;
            UPDATE cards SET created = NULL, title = NULL, type = NULL, role = NULL,
                since = NULL, holder = NULL, owner = NULL, reporter = NULL, engineer = NULL,
                tags = NULL, open = NULL, asks = NULL WHERE number IN (1, 3);",
        )
        .await
        .unwrap();

    let filled = migrate(empty.database(), TestDatabase::ROLES).await;
    let reader = ListReader {
        actor: ActorId::numbered(1),
        whole: vec![board("main")],
        reported: Vec::new(),
        owned: Vec::new(),
    };
    let every = CardFilter::default();
    let listed = store.listed(&reader, &every, None, NonZeroU16::MAX).await;
    empty.remove().await.unwrap();

    assert_eq!(filled, Ok(()));
    let listed = listed.unwrap();
    let ids: Vec<CardId> = listed.cards.iter().map(|kept| kept.id).collect();
    assert_eq!(ids, [card(4), card(3)]);
    let counts: Vec<u64> = listed.counts.iter().map(|counted| counted.cards).collect();
    assert_eq!(counts, [2]);
}

/// A run of the board's migrations gives each card that a release before kept what a list tells of it, of every organisation and past the cards that one transaction takes, and leaves a card that holds a line that this program does not read.
///
/// Scenario: 203 cards are created on `main`, in the organisation of the tests, and one in `beta`; by hand, the card 202 is given a line of a kind that this program does not know, and the payload of the card 203's line is spoilt; each card's row is read. Then the database is brought back to the shape before the columns that a list reads and the asks that wait: they are dropped, and their two migrations are taken out of the history. The board's migrations are run, each card's row is read, and they are run again.
///
/// Expected behavior:
/// - both runs end well;
/// - after the first, the rows of `beta`'s card and of the cards 1 to 201 are as they were, each column among them;
/// - the cards 202 and 203 alone hold no number of the line that created them;
/// - the second run changes no row.
#[tokio::test]
async fn a_run_of_the_migrations_gives_the_cards_kept_before_what_a_list_tells_of_them() {
    let empty = Empty::create().await.unwrap();
    created_to(&empty.store(), 203).await;
    created_to(&empty.store_of(&organisation("beta")), 1).await;
    empty
        .write_by_hand(ByHand::Line {
            card: Some(card(202)),
            kind: "card.unknown".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    empty
        .write_by_hand(ByHand::Payload(203, "{}".to_owned()))
        .await;
    let before = rows(&empty).await;
    empty
        .kept(
            "ALTER TABLE cards DROP COLUMN created, DROP COLUMN title, DROP COLUMN type,
                DROP COLUMN role, DROP COLUMN since, DROP COLUMN holder, DROP COLUMN owner,
                DROP COLUMN reporter, DROP COLUMN engineer, DROP COLUMN tags, DROP COLUMN open,
                DROP COLUMN asks",
        )
        .await
        .unwrap();
    empty.take_out_the_migration(13).await.unwrap();
    empty.take_out_the_migration(16).await.unwrap();

    let first = migrate(empty.database(), TestDatabase::ROLES).await;
    let after = rows(&empty).await;
    let mut reading = empty.database().begin().await.unwrap();
    let left: Vec<(String, i64)> =
        sqlx::query_as("SELECT org, number FROM cards WHERE created IS NULL ORDER BY number")
            .fetch_all(reading.connection())
            .await
            .unwrap();
    drop(reading);
    let second = migrate(empty.database(), TestDatabase::ROLES).await;
    let again = rows(&empty).await;
    empty.remove().await.unwrap();

    assert_eq!((first, second), (Ok(()), Ok(())));
    assert_eq!(before.len(), 204);
    assert_eq!(after[..202], before[..202]);
    assert_eq!(left, [("test".to_owned(), 202), ("test".to_owned(), 203)]);
    assert_eq!(again, after);
}

/// A line that is kept on a card that holds a line of a newer program moves the card's revision, and leaves what a list tells of it as it was.
///
/// Scenario: the card 1 is created on `main`, and by hand it is given a line of a kind that this program does not know. A unit then writes a line on it that gives it another title. The card's row is read before that unit and after it.
///
/// Expected behavior:
/// - the unit is kept;
/// - the row after it is the row before it, but that its revision went from 2 to 3.
#[tokio::test]
async fn a_line_beside_a_newer_programs_moves_the_revision_alone() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    keep_main(&store).await.unwrap();
    created_on(&store, &board("main"), card(1), 1, &[]).await;
    empty
        .write_by_hand(ByHand::Line {
            card: Some(card(1)),
            kind: "card.unknown".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    let before = rows(&empty).await;

    let kept = retitled(&store, 1).await;
    let after = rows(&empty).await;
    empty.remove().await.unwrap();

    assert_eq!(kept, Ok(()));
    let [before, after] = [before, after].map(|rows| rows.concat());
    assert!(before.contains(r#""revision": 2"#), "{before}");
    assert_eq!(
        after,
        before.replace(r#""revision": 2"#, r#""revision": 3"#)
    );
}

/// A line on a kept card waits for no unit that holds the card's board, so that the two never wait for each other: a unit that creates a card locks the board first and the log's head last, and a unit that writes a line holds the head as it writes the card's row.
///
/// Scenario: the card 1 is created on `main`. A unit locks `main`, as one that is to create a card there does, and stays open. While it does, a unit gives the card 1 another title by one line, and another unit does by two, each appended by a call of its own, as where the engine hands a card on and then moves it.
///
/// Expected behavior:
/// - both units are kept, and neither is refused as one whose lock was not given in time.
#[tokio::test]
async fn a_line_on_a_kept_card_waits_for_no_unit_that_holds_its_board() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    created_to(&store, 1).await;
    let unit = store.begin().await.unwrap();
    let (holding, _) = store.lock_board(unit, &board("main")).await.unwrap();

    let once = retitled(&store, 1).await;
    let twice = retitled(&store, 2).await;
    drop(holding);
    empty.remove().await.unwrap();

    assert_eq!((once, twice), (Ok(()), Ok(())));
}

/// Gives the card 1 another title in a unit of its own, by `lines` lines, each appended by a call of its own.
async fn retitled(store: &PostgresStore, lines: u8) -> Result<(), Failure> {
    let edited = Line {
        event: Event::CardEdited(CardEdited {
            title: Some("Another title".to_owned()),
            body: None,
            r#type: None,
            priority: None,
        }),
        ..created(card(1), &board("main"), 1)
    };
    let unit = store.begin().await?;
    let (unit, _) = store.lock(unit, card(1)).await?;
    let (mut unit, _) = store.now(unit).await?;
    for _ in 0..lines {
        unit = store.append(unit, slice::from_ref(&edited)).await?.0;
    }
    store.finish(unit).await
}
