// SPDX-License-Identifier: Apache-2.0
//! The organisation and the board that each line of the log says: the rows kept before the tables carried the organisation are the organisation `local`'s, the lines kept before a line said its board take their card's, each line that a unit appends on a card takes its card's, and a line about the organisation names none. Beside them, what each read of the log, and a capped tag's count, does of a line that does not read.

use std::num::NonZeroU16;

use board_ports::suite::{self, ByHand, Stores, board, card, created, created_on};
use board_ports::{Failure, Fed, Followed, Paged, Read, Replay, Store, Unread, UnreadLine};
use firstorder_board_infrastructure::testing::Empty;
use firstorder_board_infrastructure::{DIGESTS, HISTORY, NotMigrated, migratable, migrate};
use pg::{Failure as Postgres, TestDatabase, Unmigrated};
use wire::board::{CardId, GREATEST_EXACT, NoteAdded, Seq};
use wire::log::Event;

/// Returns the event that adds a note to a card.
pub(crate) fn noted() -> Event {
    Event::NoteAdded(NoteAdded {
        text: "noted".to_owned(),
        private: false,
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

/// Returns the line `seq`, about `card`, where it is about one, as the feed passes a note that does not read.
fn unread(seq: u64, card: Option<CardId>) -> Fed {
    Fed::Unread {
        seq: Seq::new(seq).unwrap(),
        card,
        kind: "note.added".to_owned(),
    }
}

/// Returns the failure of a read of a card of `main` that ends at the line `seq`, a note that does not read, which says the card's board, and nothing of the line's row but which it is.
fn ended_at(seq: u64) -> Failure {
    Failure::Unread(Unread {
        board: Some(board("main")),
        sentence: format!("The line {seq} of the log does not read as a line of `note.added`."),
    })
}

/// Returns the line `seq`, about `card`, where it is about one, as a replay names a note that does not read.
fn named(seq: u64, card: Option<CardId>) -> UnreadLine {
    UnreadLine {
        seq: Seq::new(seq),
        card,
        kind: "note.added".to_owned(),
    }
}

/// A line that names no card, of a kind and a shape that this program knows, that does not read is passed by a follow, and named by a replay, by its number and its kind alone.
///
/// Scenario: a line about the organisation of the kind `note.added`, in its shape 1, is written by hand with an empty body, which is not that kind's shape; the log is followed, and replayed.
///
/// Expected behavior:
/// - the follow passes the line 1 as unread, with no card and its kind `note.added`, and the head 1;
/// - the replay reads one line, folds no card, and names the line 1, with no card and its kind.
#[tokio::test]
async fn a_line_that_names_no_card_and_does_not_read_is_passed_by_a_follow_and_named_by_a_replay() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    empty
        .write_by_hand(ByHand::Line {
            card: None,
            kind: "note.added".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;

    let followed = store.follow(None, NonZeroU16::MAX).await;
    let replayed = store.replay().await;
    empty.remove().await.unwrap();

    let passed = Followed {
        lines: vec![unread(1, None)],
        head: Seq::new(1),
    };
    assert_eq!(followed, Ok(passed));
    let expected = Replay {
        cards: 0,
        newer: 0,
        lines: 1,
        drifted: Vec::new(),
        unread: vec![named(1, None)],
    };
    assert_eq!(replayed, Ok(expected));
}

/// By hand, in the lines 2 to 9 of the organisation `test`, notes on one card, what a line cannot say: a body that is another shape's, one that is no JSON, a policy's number and a cause's that are none, a shape and a revision that are none, and two times that microseconds do not count, one that never comes and one in the last year that Postgres holds.
const SPOILT: &str = r#"
    UPDATE events SET body = '{"text": ["swordfish"]}' WHERE org = 'test' AND seq = 2;
    UPDATE events SET body = 'swordfish' WHERE org = 'test' AND seq = 3;
    UPDATE events SET policy = 0 WHERE org = 'test' AND seq = 4;
    UPDATE events SET cause = 0 WHERE org = 'test' AND seq = 5;
    UPDATE events SET v = 0 WHERE org = 'test' AND seq = 6;
    UPDATE events SET revision = 0 WHERE org = 'test' AND seq = 7;
    UPDATE events SET at = 'infinity' WHERE org = 'test' AND seq = 8;
    UPDATE events SET at = '294276-12-31 00:00:00+00' WHERE org = 'test' AND seq = 9;
"#;

/// Whatever of a line on a card does not read, but its number, its card and its board, a follow and a page, of the log and of its card, pass it by its number, its card and its kind alone, in its place between the lines on both sides of it; its card does not read, in a sentence that holds none of its words; and a replay names it alike, and folds the cards whose lines read.
///
/// Scenario: the card 1 is created on `main` with eight notes, and the card 2 after it. By hand, each of the eight is spoilt in one way: its body is another shape's, or no JSON; its policy's number, its cause, its shape or its revision is 0; its time is infinite, or later than microseconds count. The log is followed; a page is read of it whole, one of the card 1 whole, and one of the card 1 of one line at the most after each number from 0 to 8; both cards are read, and the log is replayed.
///
/// Expected behavior:
/// - the follow and the page of the log hold the two creations as they were kept, and the eight lines between them as unread, on the card 1, and each line of the page is of `main`;
/// - the card 1's page is the first nine of them, in their order, and its pages of one line are the same nine, one by one, though the line 7 says the lowest revision;
/// - the card 2 reads, and the card 1 is `Unread` at the line 7: a card's lines are read by their revisions, and that line's is now the lowest;
/// - the replay reads the ten lines, folds the card 2 alone, finds no drift, and names each of the eight, in the order of their numbers.
#[tokio::test]
async fn whatever_of_a_line_does_not_read_the_feed_passes_it_and_its_card_does_not_fold() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let main = board("main");
    empty
        .kept("INSERT INTO boards (org, id, next_number) VALUES ('test', 'main', 1)")
        .await
        .unwrap();
    created_on(&store, &main, card(1), 1, &vec![noted(); 8]).await;
    created_on(&store, &main, card(2), 2, &[]).await;
    let mut expected = store.follow(None, NonZeroU16::MAX).await.unwrap().lines;
    empty.kept(SPOILT).await.unwrap();

    let followed = store.follow(None, NonZeroU16::MAX).await.unwrap().lines;
    let page = store.page(None, None, NonZeroU16::MAX).await.unwrap();
    let own = store.page(None, Some(card(1)), NonZeroU16::MAX).await;
    let mut one_by_one = Vec::new();
    for after in 0..9 {
        let next = store.page(Seq::new(after), Some(card(1)), NonZeroU16::MIN);
        one_by_one.extend(next.await.unwrap());
    }
    let stopped = store.read_card(card(1)).await.err();
    let other = store.read_card(card(2)).await;
    let replayed = store.replay().await;
    empty.remove().await.unwrap();

    for (line, seq) in expected[1..9].iter_mut().zip(2..) {
        *line = unread(seq, Some(card(1)));
    }
    assert_eq!(followed, expected);
    let paged = expected.into_iter().map(|line| Paged {
        board: Some(main.clone()),
        line,
    });
    let paged = paged.collect::<Vec<_>>();
    assert_eq!(page, paged);
    assert_eq!(own.unwrap(), paged[..9]);
    assert_eq!(one_by_one, paged[..9]);
    assert!(matches!(other, Ok(Some(Read::Card(_)))), "{other:?}");
    assert_eq!(stopped, Some(ended_at(7)));
    let expected = Replay {
        cards: 1,
        newer: 0,
        lines: 10,
        drifted: Vec::new(),
        unread: (2..=9).map(|seq| named(seq, Some(card(1)))).collect(),
    };
    assert_eq!(replayed, Ok(expected));
}

/// A replay goes on past a line whose number is no line's, and names it without one, in the place that the number gives it among the lines that do not read; and a card that holds such a line, or another that does not read, is drifted where the store keeps no row of it, and is counted newer where a newer program wrote on it too.
///
/// Scenario: the cards 1, 2 and 3 are created on `main`, a line each, and noted. By hand, the number of the card 1's note becomes 0, one below the first; the card 2's note is spoilt, and what the store keeps of that card is lost, its lines left; and the card 3's note is spoilt, and a line of a kind that this program does not know is written on that card after it; and a line of the kind `note.added` that names no card is written last, with no text of its kind, and its number becomes 2^53, one past the greatest. The log is replayed.
///
/// Expected behavior:
/// - the replay reads the eight lines and folds no card, and counts the card 3 as newer;
/// - it names the card 1's note first, with no number, then the card 2's and the card 3's by theirs, and last the line that names no card, with no number either;
/// - it finds the card 2 alone drifted.
#[tokio::test]
async fn a_replay_names_a_line_of_no_number_and_a_card_that_holds_an_unread_line_may_drift() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    empty
        .kept("INSERT INTO boards (org, id, next_number) VALUES ('test', 'main', 1)")
        .await
        .unwrap();
    for (n, number) in [(1, 1), (2, 2), (3, 3)] {
        created_on(&store, &board("main"), card(n), number, &[noted()]).await;
    }
    for row in [
        ByHand::Seq(2, 0),
        ByHand::Payload(4, "swordfish".to_owned()),
        ByHand::Unkept(card(2)),
        ByHand::Payload(6, "swordfish".to_owned()),
        ByHand::Line {
            card: Some(card(3)),
            kind: "card.weighed".to_owned(),
            v: NonZeroU16::MIN,
        },
        ByHand::Line {
            card: None,
            kind: "note.added".to_owned(),
            v: NonZeroU16::MIN,
        },
        ByHand::Seq(8, GREATEST_EXACT + 1),
    ] {
        empty.write_by_hand(row).await;
    }

    let replayed = store.replay().await;
    empty.remove().await.unwrap();

    let expected = Replay {
        cards: 0,
        newer: 1,
        lines: 8,
        drifted: vec![card(2)],
        unread: vec![
            named(0, Some(card(1))),
            named(4, Some(card(2))),
            named(6, Some(card(3))),
            named(GREATEST_EXACT + 1, None),
        ],
    };
    assert_eq!(
        (expected.unread[0].seq, expected.unread[3].seq),
        (None, None)
    );
    assert_eq!(replayed, Ok(expected));
}

/// A line whose number or whose board does not read fails the read that needs it, since nobody could then say which line was passed, or who reads it.
///
/// Scenario: the card 1 is created on `main` and noted. By hand, the note's board becomes the empty text, the one that is no board's id, and the log is followed and a page of it read; then its board is `main` again and its number 2^53, one past the greatest of a line, while the head stays at 2, and both are read again; last, its number is 0, one below the first, and both are read once more, and the card.
///
/// Expected behavior:
/// - the page is `Corrupt` at the line whose board does not read; the follow, which gives no board, passes both lines;
/// - the follow and the page are each `Corrupt` at the line whose number is past the greatest;
/// - neither meets the line whose number is below the first: each holds the creation alone, and the card is `Unread`, naming the line 0.
#[tokio::test]
async fn a_line_whose_number_or_board_does_not_read_fails_the_read_that_needs_it() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    empty
        .kept("INSERT INTO boards (org, id, next_number) VALUES ('test', 'main', 1)")
        .await
        .unwrap();
    created_on(&store, &board("main"), card(1), 1, &[noted()]).await;
    empty
        .kept("UPDATE events SET board = '' WHERE org = 'test' AND seq = 2")
        .await
        .unwrap();
    let boardless = store.page(None, None, NonZeroU16::MAX).await.err();
    let passed = store.follow(None, NonZeroU16::MAX).await.unwrap();
    empty
        .kept("UPDATE events SET board = 'main', seq = 9007199254740992 WHERE org = 'test' AND seq = 2")
        .await
        .unwrap();
    let followed = store.follow(None, NonZeroU16::MAX).await.err();
    let page = store.page(None, None, NonZeroU16::MAX).await.err();
    empty
        .kept("UPDATE events SET seq = 0 WHERE org = 'test' AND seq = 9007199254740992")
        .await
        .unwrap();
    let unmet = store.follow(None, NonZeroU16::MAX).await.unwrap();
    let unshown = store.page(None, None, NonZeroU16::MAX).await.unwrap();
    let stopped = store.read_card(card(1)).await.err();
    empty.remove().await.unwrap();

    let corrupt = |sentence: &str| Some(Failure::Corrupt(sentence.to_owned()));
    assert_eq!(
        boardless,
        corrupt("The line 2 of the log names the board ``, which is no board's id.")
    );
    assert_eq!(passed.lines.len(), 2);
    let numberless = corrupt("The `seq` 9007199254740992 is no line's number.");
    assert_eq!((followed, page), (numberless.clone(), numberless));
    assert_eq!((unmet.lines.len(), unshown.len()), (1, 1));
    assert_eq!(stopped, Some(ended_at(0)));
}

/// A capped tag's count goes past a line that does not read, and counts by the lines that do, so that a spoilt line of one card stops no create of another.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_capped_tags_count_goes_past_a_line_that_does_not_read() {
    let empty = Empty::create().await.unwrap();
    suite::a_capped_tags_count_goes_past_a_line_that_does_not_read(&empty).await;
    empty.remove().await.unwrap();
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
