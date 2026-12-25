// SPDX-License-Identifier: Apache-2.0
//! The organisation and the board that each line of the log says: the rows kept before either was said are the organisation `local`'s and their lines take their card's board, each line that a unit appends on a card takes its card's, and a line about the organisation names none.

use std::num::NonZeroU16;

use board_ports::suite::{ByHand, Stores, board, card, created, created_on};
use board_ports::{Failure, Store};
use firstorder_board_infrastructure::testing::Empty;
use firstorder_board_infrastructure::{HISTORY, migrate};
use pg::TestDatabase;
use sqlx::migrate::Migrator;
use wire::board::NoteAdded;
use wire::log::Event;

/// Returns the event that adds a note to a card.
fn noted() -> Event {
    Event::NoteAdded(NoteAdded {
        text: "noted".to_owned(),
    })
}

/// The rows that a release before the board's tables carried the organisation kept, which name none, are the organisation `local`'s, the one that each such release served, and each line that it kept on a card takes the board of its card, as its row says it.
///
/// Scenario: on an empty database, the board's migrations before the one that gives its tables the organisation are run under their history; the boards `main` and `side` are kept by hand, a card on each, a line on each card and the head, naming no organisation, as such a release keeps them; then the board's migrations all run, and every row's organisation, the head's number and the lines' boards are read.
///
/// Expected behavior:
/// - the migrations run;
/// - every row of the boards, the cards, the lines and the head is `local`'s, and its head stands at 2;
/// - the line on the card of `main` says `main`, and the line on the card of `side` says `side`.
#[tokio::test]
async fn the_rows_kept_before_are_the_local_organisations_and_their_lines_take_their_cards_board() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    let before: Vec<_> = sqlx::migrate!()
        .iter()
        .filter(|migration| migration.version < 4)
        .cloned()
        .collect();
    pg::migrate(
        empty.database(),
        HISTORY,
        Migrator::with_migrations(before),
        &TestDatabase::ROLES.told(),
    )
    .await
    .unwrap();
    empty
        .kept(
            "INSERT INTO boards (id, next_number) VALUES ('main', 2), ('side', 2);
            INSERT INTO cards (id, board, number, revision) VALUES
                ('00000000-0000-0000-0000-000000000001', 'main', 1, 1),
                ('00000000-0000-0000-0000-000000000002', 'side', 1, 1);
            INSERT INTO events (seq, card, revision, at, actor, via, kind, v, body, policy)
            SELECT seq, card, 1, now(), card, 'laptop', 'card.created', 1, '{}', 1
            FROM (VALUES (1, '00000000-0000-0000-0000-000000000001'::uuid),
                (2, '00000000-0000-0000-0000-000000000002'::uuid)) AS lines (seq, card);
            UPDATE head SET seq = 2;",
        )
        .await
        .unwrap();

    let migrated = migrate(empty.database(), TestDatabase::ROLES).await;
    let mut reading = empty.database().begin().await.unwrap();
    let organisations: Vec<(String, i64)> = sqlx::query_as(
        "SELECT org, count(*) FROM (SELECT org FROM boards UNION ALL SELECT org FROM cards
            UNION ALL SELECT org FROM events UNION ALL SELECT org FROM head) AS kept (org)
        GROUP BY org",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap();
    let head: i64 = sqlx::query_scalar("SELECT seq FROM head WHERE org = 'local'")
        .fetch_one(reading.connection())
        .await
        .unwrap();
    let boards: Vec<Option<String>> = sqlx::query_scalar("SELECT board FROM events ORDER BY seq")
        .fetch_all(reading.connection())
        .await
        .unwrap();
    drop(reading);
    empty.remove().await.unwrap();

    assert_eq!(migrated, Ok(()));
    assert_eq!(organisations, [("local".to_owned(), 7)]);
    assert_eq!(head, 2);
    assert_eq!(boards, [Some("main".to_owned()), Some("side".to_owned())]);
}

/// A line that names no card, of a kind and a shape that this program knows, that does not read is `Corrupt` in a replay as in a follow, in the same words.
///
/// Scenario: a line about the organisation of the kind `note.added`, in its shape 1, is written by hand with an empty body, which is not that kind's shape; the log is followed, and replayed.
///
/// Expected behavior:
/// - the follow and the replay are each `Corrupt`, naming the line 1 and its kind `note.added`.
#[tokio::test]
async fn a_line_that_names_no_card_and_does_not_read_is_corrupt_in_a_replay_as_in_a_follow() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    empty
        .write_by_hand(ByHand::Line {
            card: None,
            kind: "note.added".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;

    let followed = store.follow(None, NonZeroU16::MAX).await.err();
    let replayed = store.replay().await.err();
    empty.remove().await.unwrap();

    let unread = Failure::Corrupt(
        "The line 1 of the log does not read as a line of `note.added`.".to_owned(),
    );
    assert_eq!((followed, replayed), (Some(unread.clone()), Some(unread)));
}

/// Each line that a unit appends on a card says the board of its card, its creation and the lines after it alike, and a line about the organisation says none.
///
/// Scenario: the boards `main` and `side` are kept by hand; a unit creates the card 1 on `main`, and another the card 2 on `side` with a note beside its creation; a line about the organisation is written by hand; a last unit notes the card 1. The board that each line of the log says is read, in the order of the lines.
///
/// Expected behavior:
/// - the lines say `main`, `side`, `side`, none and `main`.
#[tokio::test]
async fn each_line_on_a_card_says_its_cards_board_and_one_about_the_organisation_none() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    empty
        .kept("INSERT INTO boards (org, id, next_number) VALUES ('test', 'main', 1), ('test', 'side', 1)")
        .await
        .unwrap();
    let (main, side) = (board("main"), board("side"));

    created_on(&store, &main, card(1), 1, &[]).await;
    created_on(&store, &side, card(2), 1, &[noted()]).await;
    empty
        .write_by_hand(ByHand::Line {
            card: None,
            kind: "org.unknown".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    let mut again = created(card(1), &main, 1);
    again.event = noted();
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store.append(unit, &[again]).await.unwrap();
    store.finish(unit).await.unwrap();
    let boards = empty
        .kept(
            "DO $$ BEGIN
            IF (SELECT array_agg(coalesce(board, '-') ORDER BY seq) FROM events WHERE org = 'test')
                IS DISTINCT FROM ARRAY['main', 'side', 'side', '-', 'main'] THEN
                RAISE 'the lines say the boards %',
                    (SELECT array_agg(coalesce(board, '-') ORDER BY seq) FROM events WHERE org = 'test');
            END IF;
            END $$",
        )
        .await;
    empty.remove().await.unwrap();

    assert_eq!(boards.err(), None);
}
