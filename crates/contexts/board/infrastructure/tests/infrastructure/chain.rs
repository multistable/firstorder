// SPDX-License-Identifier: Apache-2.0
//! The log's chain on Postgres: the store held to each clause of its port's suite on it, each on a fresh database of the board's shape, the clause of two organisations as either database role; the sentence that refuses a line with no canonical text; and what only Postgres shows, which bytes a line's digests and its salt may be, and that the salts of a store that `serve` builds are drawn anew for each line.

use std::collections::BTreeSet;
use std::num::NonZeroU16;

use board_domain::chain::Whole;
use board_ports::suite::{Stores, board, card, created, created_on};
use board_ports::{Chained, Failure, Store, suite};
use firstorder_board_infrastructure::PostgresStore;
use firstorder_board_infrastructure::testing::{DatabaseRole, Empty, keep_main};
use jiff::Timestamp;
use pg::TestDatabase;
use serde_json::json;
use wire::board::{LinkAdded, LinkId, LinkKind, Seq};
use wire::log::Event;
use wire::{Open, Time};

use crate::lines::noted;

/// Each line is kept with a salt of its own, the digest of the line before it and its own digest, and a run of lines reads back as a chain that holds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_line_is_kept_with_its_digest_and_that_of_the_line_before_it() {
    let empty = Empty::create().await.unwrap();
    suite::each_line_is_kept_with_its_digest_and_that_of_the_line_before_it(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit appends a line that names no card beside a card's: it takes the next `seq` and the log's chain, and moves no card's revision.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_line_that_names_no_card_is_appended_and_moves_no_revision() {
    let empty = Empty::create().await.unwrap();
    suite::a_line_that_names_no_card_is_appended_and_moves_no_revision(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two units at once, the second carries on from the line that the first kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_units_at_once_the_second_carries_on_from_the_firsts_line() {
    let empty = Empty::create().await.unwrap();
    suite::of_two_units_at_once_the_second_carries_on_from_the_firsts_line(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation's log is a chain of its own.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_organisations_lines_are_a_chain_of_their_own() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::each_organisations_lines_are_a_chain_of_their_own(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation's log is a chain of its own, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_organisations_lines_are_a_chain_of_their_own_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::each_organisations_lines_are_a_chain_of_their_own(&empty).await;
    empty.remove().await.unwrap();
}

/// A line changed or taken out by hand is found at its place.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_line_changed_or_taken_out_by_hand_is_found_at_its_place() {
    let empty = Empty::create().await.unwrap();
    suite::a_line_changed_or_taken_out_by_hand_is_found_at_its_place(&empty).await;
    empty.remove().await.unwrap();
}

/// A line taken from the log's end shows against the head.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_line_taken_from_the_logs_end_shows_against_its_head() {
    let empty = Empty::create().await.unwrap();
    suite::a_line_taken_from_the_logs_end_shows_against_its_head(&empty).await;
    empty.remove().await.unwrap();
}

/// A row that does not read as a line is reported broken at its number.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_row_that_is_no_line_is_reported_broken_with_its_number() {
    let empty = Empty::create().await.unwrap();
    suite::a_row_that_is_no_line_is_reported_broken_with_its_number(&empty).await;
    empty.remove().await.unwrap();
}

/// A line that has no canonical text is refused, and nothing of its unit is kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_line_with_no_canonical_text_is_misused_and_nothing_is_kept() {
    let empty = Empty::create().await.unwrap();
    suite::a_line_with_no_canonical_text_is_misused_and_nothing_is_kept(&empty).await;
    empty.remove().await.unwrap();
}

/// The refusal of a line that has no canonical text names each reason that a line has none, so that who wrote it finds its own among them.
///
/// Scenario: a card is created and noted, and a unit appends a line that links it to a target of a form that this program does not know, whose locator holds the fraction 0.5.
///
/// Expected behavior:
/// - the append is `Misused`, and its sentence names a number of the line too far from 0, and of its payload: that it is not JSON, nests too deep, writes a name twice in one object, holds half a surrogate pair, or holds a number that is a fraction or is written in another way than a whole number is.
#[tokio::test]
async fn the_refusal_of_a_line_with_no_canonical_text_names_each_reason() {
    let empty = Empty::create().await.unwrap();
    let store = noted_store(empty.store()).await;
    let mut linking = created(card(1), &board("main"), 1);
    linking.event = Event::LinkAdded(LinkAdded {
        link: LinkId::numbered(1),
        kind: LinkKind::try_from("related".to_owned()).unwrap(),
        target: Open::Unknown(json!({ "form": "place", "locator": { "at": 0.5 } })),
    });

    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let refused = store.append(unit, &[linking]).await.err();
    empty.remove().await.unwrap();

    assert_eq!(
        refused,
        Some(Failure::Misused(
            "`append` wrote a line that has no canonical text, and so no digest: a number of it is further from 0 than 2^53 − 1, or its payload is not JSON, nests deeper than 127 levels, writes a name twice in one object, holds half a surrogate pair, or holds a number that is a fraction or is written with a point, with an exponent or as `-0`."
        ))
    );
}

/// The database holds a line's digests to 32 bytes and its salt to 16, and an absent digest of the line before to an organisation's first line alone; a salt of sixteen zero bytes, as a blanked one is, is a value like any other.
///
/// Scenario: a card is created and noted, the lines 1 and 2. By hand, each of these is asked of a row, in a transaction of its own: a digest, a digest of the line before and a salt one byte short, and one byte long; a digest and a salt absent; a digest of the line before on the line 1, and none on the line 2. Then the line 2's payload is blanked, and its salt is set to sixteen zero bytes, and the log is read for the check with that line named as redacted, and with none.
///
/// Expected behavior:
/// - each of the first ten is refused: the codes of a check, `23514`, and, where a column that is required is absent, of a null, `23502`;
/// - the blanking is kept, and the check then finds the run whole with one line redacted, and broken where the line is not named as redacted.
#[tokio::test]
async fn the_database_holds_the_lengths_of_a_lines_digests_and_its_salt() {
    let empty = Empty::create().await.unwrap();
    let store = noted_store(empty.store()).await;
    let mut refused = Vec::new();
    for statement in [
        "UPDATE events SET digest = substr(digest, 2) WHERE seq = 2",
        "UPDATE events SET digest = digest || '\\x00' WHERE seq = 2",
        "UPDATE events SET prev = substr(prev, 2) WHERE seq = 2",
        "UPDATE events SET prev = prev || '\\x00' WHERE seq = 2",
        "UPDATE events SET salt = substr(salt, 2) WHERE seq = 2",
        "UPDATE events SET salt = salt || '\\x00' WHERE seq = 2",
        "UPDATE events SET prev = digest WHERE seq = 1",
        "UPDATE events SET prev = NULL WHERE seq = 2",
        "UPDATE events SET digest = NULL WHERE seq = 2",
        "UPDATE events SET salt = NULL WHERE seq = 2",
    ] {
        let kept = empty.kept(statement).await;
        refused.push(kept.err().map(|failure| TestDatabase::code(&failure)));
    }
    empty
        .kept(
            "UPDATE events SET body = '{}', salt = '\\x00000000000000000000000000000000'
            WHERE seq = 2",
        )
        .await
        .unwrap();

    let run = store.chained(None, NonZeroU16::MAX).await.unwrap();
    empty.remove().await.unwrap();

    let check = Some("23514".to_owned());
    let null = Some("23502".to_owned());
    assert_eq!(refused[..8], vec![check; 8]);
    assert_eq!(refused[8..], vec![null; 2]);
    let two = Seq::new(2).unwrap();
    let named = run.verify(None, &BTreeSet::from([two]));
    assert_eq!(
        named.map(|Whole { tip, redacted }| (tip.unwrap().seq, redacted)),
        Ok((two, 1))
    );
    assert_eq!(
        run.verify(None, &BTreeSet::new())
            .map_err(|broken| broken.seq),
        Err(two)
    );
}

/// A row whose time is no instant, or whose number is no line's, is reported, and never passed over.
///
/// Scenario: a card is created and noted, the lines 1 and 2. By hand, the time of the line 2 is set past every instant, and the log is read for the check; then that line's number is set below the first, to -7, and it is read again.
///
/// Expected behavior:
/// - the first run holds the line 1 and names the row 2 as no line;
/// - the second read is `Corrupt`, naming -7.
#[tokio::test]
async fn a_row_of_no_instant_or_of_no_lines_number_is_reported() {
    let empty = Empty::create().await.unwrap();
    let store = noted_store(empty.store()).await;
    empty
        .kept("UPDATE events SET at = 'infinity' WHERE seq = 2")
        .await
        .unwrap();
    let timeless = store.chained(None, NonZeroU16::MAX).await.unwrap();
    empty
        .kept("UPDATE events SET seq = -7 WHERE seq = 2")
        .await
        .unwrap();

    let numberless = store.chained(None, NonZeroU16::MAX).await.err();
    empty.remove().await.unwrap();

    assert_eq!(
        (timeless.lines.len(), timeless.unreadable),
        (1, Seq::new(2))
    );
    assert_eq!(
        numberless,
        Some(board_ports::Failure::Corrupt(
            "The `seq` -7 is no line's number.".to_owned()
        ))
    );
}

/// The salts of a store built as `serve` builds it are drawn from the system for each line; those of the tests' stores are counted, so that one unit keeps the same digests on every database at one time.
///
/// Scenario: on each of two databases, a card is created and noted through the tests' store, its clock fixed at one instant, and the log is read; then a second card is, through a store built from the database alone, and the salts of its lines are read.
///
/// Expected behavior:
/// - no two of the four drawn salts are the same, and none is a count, nor sixteen zero bytes;
/// - the counted ones are 1 and 2 on each database, and the digests of one database are those of the other.
#[tokio::test]
async fn a_lines_salt_is_drawn_for_it_alone_and_the_tests_count_theirs() {
    let at = Time::from(Timestamp::new(1_700_000_000, 0).unwrap());
    let mut drawn = BTreeSet::new();
    let mut counted = Vec::new();
    for _ in 0..2 {
        let empty = Empty::create().await.unwrap();
        let store = noted_store(empty.fixed(at)).await;
        counted.push(store.chained(None, NonZeroU16::MAX).await.unwrap());
        let served = PostgresStore::new(empty.bound());
        created_on(&served, &board("main"), card(2), 2, &[noted()]).await;
        let after = Seq::new(2);
        let run = served.chained(after, NonZeroU16::MAX).await.unwrap();
        drawn.extend(salts(&run));
        empty.remove().await.unwrap();
    }

    assert_eq!(drawn.len(), 4);
    assert!(
        drawn.iter().all(|salt| *salt > u128::from(u64::MAX)),
        "{drawn:?}"
    );
    assert_eq!(salts(&counted[0]), [1, 2]);
    assert_eq!(counted[0], counted[1]);
}

/// Keeps the board `main` through `store`, creates the card 1 on it with a note beside its creation, the lines 1 and 2, and returns the store.
async fn noted_store(store: PostgresStore) -> PostgresStore {
    keep_main(&store).await.unwrap();
    created_on(&store, &board("main"), card(1), 1, &[noted()]).await;
    store
}

/// Returns the salt of each line of `run`, as the number that its bytes are, the most significant first.
fn salts(run: &Chained) -> Vec<u128> {
    run.lines
        .iter()
        .map(|line| u128::from_be_bytes(line.salt.0))
        .collect()
}
