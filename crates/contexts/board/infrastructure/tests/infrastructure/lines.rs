// SPDX-License-Identifier: Apache-2.0
//! The board that each line of the log says: the lines kept before it was said take their card's, each line that a unit appends on a card takes its card's, and a line about the organisation names none.

use std::num::NonZeroU16;

use board_ports::suite::{ByHand, Stores, board, card, created};
use board_ports::{Failure, Line, Store};
use firstorder_board_infrastructure::PostgresStore;
use firstorder_board_infrastructure::testing::Empty;
use pg::TestDatabase;
use wire::board::{BoardId, CardId, NoteAdded};
use wire::log::Event;

/// Creates `card` on `board`, numbered `number`, in a unit of `store`'s own, with the lines that `after` makes of the creation's line beside it, and keeps it.
async fn created_on(
    store: &PostgresStore,
    board: &BoardId,
    card: CardId,
    number: u32,
    after: &[fn(Line) -> Line],
) {
    let made = created(card, board, number);
    let mut lines = vec![made.clone()];
    lines.extend(after.iter().map(|each| each(made.clone())));
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock_board(unit, board).await.unwrap();
    let (unit, _) = store.lock(unit, card).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store.append(unit, &lines).await.unwrap();
    store.finish(unit).await.unwrap();
}

/// Returns `line` as a line that adds a note to its card, in place of its event.
fn noted(mut line: Line) -> Line {
    line.event = Event::NoteAdded(NoteAdded {
        text: "noted".to_owned(),
    });
    line
}

/// The lines that the log held before its lines said their board each take the board of their card, as its row says it.
///
/// Scenario: on an empty database, the board's migrations up to the one before lines say their board are run by hand; the boards `main` and `side` are kept, a card on each, and a line on each card; then the migration that makes lines say their board is run, and the lines' boards are compared with their cards'.
///
/// Expected behavior:
/// - the migration runs;
/// - the line on the card of `main` says `main`, and the line on the card of `side` says `side`.
#[tokio::test]
async fn the_lines_kept_before_take_their_cards_board() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    for migration in [
        include_str!("../../migrations/0001_the_log.sql"),
        include_str!("../../migrations/0002_keys.sql"),
        include_str!("../../migrations/0003_links.sql"),
        include_str!("../../migrations/0004_the_log_by_organisation.sql"),
    ] {
        empty.kept(migration).await.unwrap();
    }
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

    let migrated = empty
        .kept(include_str!(
            "../../migrations/0005_lines_that_name_no_card.sql"
        ))
        .await;
    let boards = empty
        .kept(
            "DO $$ BEGIN
            IF (SELECT array_agg(board ORDER BY seq) FROM events) IS DISTINCT FROM ARRAY['main', 'side'] THEN
                RAISE 'the lines say the boards %', (SELECT array_agg(board ORDER BY seq) FROM events);
            END IF;
            END $$",
        )
        .await;
    empty.remove().await.unwrap();

    assert_eq!(migrated.err(), None);
    assert_eq!(boards.err(), None);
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
    created_on(&store, &side, card(2), 1, &[noted]).await;
    empty
        .write_by_hand(ByHand::Line {
            card: None,
            kind: "org.unknown".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store
        .append(unit, &[noted(created(card(1), &main, 1))])
        .await
        .unwrap();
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
