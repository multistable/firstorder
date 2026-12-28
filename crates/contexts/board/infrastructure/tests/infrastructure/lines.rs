// SPDX-License-Identifier: Apache-2.0
//! The organisation and the board that each line of the log says: the rows kept before the tables carried the organisation are the organisation `local`'s, the lines kept before a line said its board take their card's, each line that a unit appends on a card takes its card's, and a line about the organisation names none.

use std::num::NonZeroU16;

use board_ports::suite::{ByHand, Stores, board, card, created, created_on};
use board_ports::{Failure, Store};
use firstorder_board_infrastructure::testing::Empty;
use firstorder_board_infrastructure::{DIGESTS, HISTORY, NotMigrated, migratable, migrate};
use pg::{Failure as Postgres, TestDatabase, Unmigrated};
use wire::board::NoteAdded;
use wire::log::Event;

/// Returns the event that adds a note to a card.
pub(crate) fn noted() -> Event {
    Event::NoteAdded(NoteAdded {
        text: "noted".to_owned(),
    })
}

/// Returns an empty database on which a release before ran the board's migrations below `first` under their history, and kept by hand, naming no organisation, the boards `main` and `side`, a card on each, a line on each card, the head at 2, a policy, a receipt and a link; with what a run of the board's migrations below [`DIGESTS`] then answered.
async fn kept_before(first: i64) -> (Empty, Result<(), Unmigrated>) {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(first).await.unwrap();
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
            UPDATE head SET seq = 2;
            INSERT INTO policies (number, files) VALUES (1, '{}');
            INSERT INTO keys (actor, key, card, command, receipt, at)
            VALUES ('00000000-0000-0000-0000-000000000009', 'k',
                '00000000-0000-0000-0000-000000000001', '{}', '{}', now());
            INSERT INTO links (card, link, form, locator)
            VALUES ('00000000-0000-0000-0000-000000000001',
                '00000000-0000-0000-0000-000000000003', 'address', '\"https://example.com\"');",
        )
        .await
        .unwrap();
    let migrated = empty.migrated_below(DIGESTS).await;
    (empty, migrated)
}

/// The lines that the log held before its lines said their board each take the board of their card, as its row says it.
///
/// Scenario: on an empty database, the board's migrations up to the one before lines say their board are run under their history; the boards `main` and `side` are kept, a card on each, and a line on each card; then the board's migrations before the one that keeps each line with its digest run, the one that makes lines say their board among them, and the lines' boards are read in their order.
///
/// Expected behavior:
/// - the migrations run;
/// - the line on the card of `main` says `main`, and the line on the card of `side` says `side`.
#[tokio::test]
async fn the_lines_kept_before_take_their_cards_board() {
    let (empty, migrated) = kept_before(5).await;
    let mut reading = empty.database().begin().await.unwrap();
    let boards: Vec<Option<String>> = sqlx::query_scalar("SELECT board FROM events ORDER BY seq")
        .fetch_all(reading.connection())
        .await
        .unwrap();
    drop(reading);
    empty.remove().await.unwrap();

    assert_eq!(migrated, Ok(()));
    assert_eq!(boards, [Some("main".to_owned()), Some("side".to_owned())]);
}

/// The rows that a release before the board's tables carried the organisation kept, which name none, are the organisation `local`'s, the one that each such release served, its head among them.
///
/// Scenario: on an empty database, the board's migrations before the one that gives its tables the organisation are run under their history; the boards `main` and `side` are kept, a card on each, a line on each card, the head, a policy, a receipt and a link, naming no organisation, as such a release keeps them; then the board's migrations before the one that keeps each line with its digest run, and the organisation of every row, and the number of `local`'s head, are read.
///
/// Expected behavior:
/// - the migrations run;
/// - each of the ten rows of the seven tables, the boards, the cards, the lines, the head, the policies, the receipts and the links, is `local`'s, and no other organisation's;
/// - `local`'s head stands at 2.
#[tokio::test]
async fn the_rows_kept_before_the_organisation_are_the_local_organisations() {
    let (empty, migrated) = kept_before(4).await;
    let mut reading = empty.database().begin().await.unwrap();
    let organisations: Vec<(String, i64)> = sqlx::query_as(
        "SELECT org, count(*) FROM (SELECT org FROM boards UNION ALL SELECT org FROM cards
            UNION ALL SELECT org FROM events UNION ALL SELECT org FROM head
            UNION ALL SELECT org FROM policies UNION ALL SELECT org FROM keys
            UNION ALL SELECT org FROM links) AS kept (org)
        GROUP BY org",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap();
    let head: i64 = sqlx::query_scalar("SELECT seq FROM head WHERE org = 'local'")
        .fetch_one(reading.connection())
        .await
        .unwrap();
    drop(reading);
    empty.remove().await.unwrap();

    assert_eq!(migrated, Ok(()));
    assert_eq!(organisations, [("local".to_owned(), 10)]);
    assert_eq!(head, 2);
}

/// A database whose log holds a line that was kept without a digest is refused by the migration that keeps each line with one, with why and what to do, and is left as it was; one that holds no line takes it.
///
/// Scenario: on two empty databases, the board's migrations before that one are run under their history. On the first, two lines are kept as such a release keeps them, and then all the board's migrations are run, told both database roles, as `pg` runs them and then as the board does; whether they would run is asked beside; the versions that its history then holds are read, and its lines counted. On the second, which holds no line, the same is asked, and they are run too.
///
/// Expected behavior:
/// - the first run is refused, with the migration's own code, `UD001`, and the sentence that says why and what to do;
/// - the board's own run is refused as one of lines that carry no digest, in the program's sentence, and so is the question;
/// - the first database's history holds the migrations that it held, and its log the two lines;
/// - on the second, the question is answered well, and the run ends well.
#[tokio::test]
async fn a_log_whose_lines_carry_no_digest_is_refused_and_left_as_it_was() {
    let (empty, before) = kept_before(DIGESTS).await;
    let told = TestDatabase::ROLES.told();

    let refused = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), &told).await;
    let run = migrate(empty.database(), TestDatabase::ROLES).await;
    let asked = migratable(empty.database()).await;
    let versions = empty.versions().await.unwrap();
    let mut reading = empty.database().begin().await.unwrap();
    let lines: i64 = sqlx::query_scalar("SELECT count(*) FROM events")
        .fetch_one(reading.connection())
        .await
        .unwrap();
    drop(reading);
    empty.remove().await.unwrap();
    let lineless = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    lineless.migrated_below(DIGESTS).await.unwrap();
    let answered = migratable(lineless.database()).await;
    let taken = migrate(lineless.database(), TestDatabase::ROLES).await;
    lineless.remove().await.unwrap();

    assert_eq!(before, Ok(()));
    assert_eq!(
        refused,
        Err(Unmigrated::Failed(Postgres::Reported {
            code: Some("UD001".to_owned()),
            words: "The log of this database holds lines that were kept without a digest, and a digest given to them now would vouch for nothing: begin the log again on a new, empty database. The board's tables are left as they were.".to_owned(),
        }))
    );
    let undigested = Err(NotMigrated::Undigested(
        "Its log holds lines that were kept without a digest, and a digest given to them now would vouch for nothing.",
    ));
    assert_eq!((run, asked), (undigested.clone(), undigested));
    assert_eq!(versions, (1..DIGESTS).collect::<Vec<_>>());
    assert_eq!(lines, 2);
    assert_eq!((answered, taken), (Ok(()), Ok(())));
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
