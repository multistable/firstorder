// SPDX-License-Identifier: Apache-2.0
//! The replay that `dev replay` runs, on a test database of its own, in the test's own process: a log that folds as kept, those of several organisations and those of none, in `unlisted` that of an organisation that access does not list, and a head that does not read, a line that does not read, an organisation that cannot be read, in `lost` one whose read lost its connection, a card changed by hand or whose row is gone, a database whose every transaction only reads, a newer program's history and lines, a database that keeps no history of the board's or one behind it or access's, and one that cannot be reached.

mod lost;
mod unlisted;

use std::num::NonZeroU16;

use board_infrastructure::PostgresStore;
use board_infrastructure::testing::{Empty, keep_main};
use board_ports::suite::{ByHand, board, card, created_on};
use cli::Refused;
use pg::TestDatabase;
use serde_json::json;
use wire::Code;
use wire::access::OrganisationId;
use wire::board::{CardId, DriftedCard, NoteAdded, ReplayFound, Replayed, Seq, UnreadLine};
use wire::log::Event;

use crate::database::local_id;
use crate::database::tests::{by_password, opener};
use crate::handed::{address, address_as};
use crate::refused::parts;
use crate::unreached::NOWHERE;

/// Replays the database at `database`, logged in to by the password that its address holds.
async fn replayed(database: &str) -> Result<ReplayFound, Box<Refused>> {
    super::replayed(&opener(), &by_password(database)).await
}

/// Makes a database of the tables that a replay reads, the board's and access's, that keeps no organisation.
async fn no_organisation() -> Empty {
    let empty = Empty::create().await.unwrap();
    access_infrastructure::migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    empty
}

/// Makes a database as [`no_organisation`] does, which keeps the organisations `acme`, `beta`, which was removed, and `gamma`.
async fn three_organisations() -> Empty {
    let empty = no_organisation().await;
    empty
        .kept(
            "INSERT INTO organisations (id, made, removed)
            VALUES ('acme', now(), NULL), ('beta', now(), now()), ('gamma', now(), NULL)",
        )
        .await
        .unwrap();
    empty
}

/// Keeps the board `main` in the organisation `organisation` of `empty`, and creates on it each card of `cards`, by its number, by a unit of its own, with as many notes after its creation as it is given.
async fn cards_of(empty: &Empty, organisation: &OrganisationId, cards: &[(u8, usize)]) {
    let bound = access_infrastructure::bound(empty.database().clone(), organisation);
    let store = PostgresStore::new(bound);
    keep_main(&store).await.unwrap();
    let noted = Event::NoteAdded(NoteAdded {
        text: "noted".to_owned(),
    });
    for (number, (id, notes)) in (1..).zip(cards) {
        let after = vec![noted.clone(); *notes];
        created_on(&store, &board("main"), card(*id), number, &after).await;
    }
}

/// Makes a database as [`no_organisation`] does, which keeps the organisation that `up` makes, with the board `main` and the cards 1 and 2 on it, one line each.
async fn two_cards() -> Empty {
    let empty = no_organisation().await;
    empty
        .kept("INSERT INTO organisations (id, made) VALUES ('local', now())")
        .await
        .unwrap();
    cards_of(&empty, &local_id().unwrap(), &[(1, 0), (2, 0)]).await;
    empty
}

/// Returns the organisation whose id is `id`.
fn organisation(id: &str) -> OrganisationId {
    id.parse().unwrap()
}

/// Returns what a replay finds that counts `counts`, organisations, cards, lines and newer ones, and names each card of `drifted`, by its organisation, and no line.
fn found(
    [organisations, cards, lines, newer]: [u64; 4],
    drifted: &[(&str, CardId)],
) -> ReplayFound {
    let drifted = drifted.iter().map(|(id, card)| DriftedCard {
        organisation: organisation(id),
        card: *card,
    });
    ReplayFound {
        replayed: Replayed::new(organisations, cards, lines, newer).unwrap(),
        drifted: drifted.collect(),
        unread: Vec::new(),
    }
}

/// A log whose every card folds as kept answers how much it folded, and names no card.
///
/// Scenario: two cards are created in one organisation, one line each, and the database is replayed.
///
/// Expected behavior:
/// - it answers 1 organisation, 2 cards, 2 lines, none newer, and no card that drifted.
#[tokio::test]
async fn a_log_that_folds_as_kept_answers_its_counts() {
    let empty = two_cards().await;

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    assert_eq!(answer.ok(), Some(found([1, 2, 2, 0], &[])));
}

/// Every organisation that the database keeps is replayed, one that was removed among them and one whose log holds nothing, the counts are sums over them all, and a card that drifted is named with its own organisation, so that it is told from the card of the same id of another.
///
/// Scenario: `acme` holds the card 1, of one line; `beta`, which was removed, holds a card 1 too, of two lines, and the card 2, of one; and `gamma` holds nothing. The revision that the store keeps of `beta`'s card 1 is set by hand to 5, and the database is replayed.
///
/// Expected behavior:
/// - it answers 3 organisations, 3 cards and 4 lines, none newer;
/// - it names the card 1 of `beta`, and no other, as drifted.
#[tokio::test]
async fn every_organisation_is_replayed_and_a_card_is_named_with_its_own() {
    let empty = three_organisations().await;
    cards_of(&empty, &organisation("acme"), &[(1, 0)]).await;
    cards_of(&empty, &organisation("beta"), &[(1, 1), (2, 0)]).await;
    let moved = ByHand::Revision(card(1), 5);
    empty.write_in(&organisation("beta"), moved).await.unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    assert_eq!(answer.ok(), Some(found([3, 3, 4, 0], &[("beta", card(1))])));
}

/// A database that shows the command no organisation is refused `usage`, since a replay of nothing proves nothing: one that keeps none, and one that keeps some, where the command is logged in to it as a role that a row rule shows none.
///
/// Scenario: a database that keeps no organisation is replayed; then one that keeps three, by the callers' database role.
///
/// Expected behavior:
/// - each is refused `usage`, whose message says that nothing was replayed, and whose details name the database alone;
/// - the fix of each says to name the database that `serve` serves on, and to log in to it as the role that owns its tables.
#[tokio::test]
async fn a_database_that_shows_no_organisation_is_refused() {
    let none = no_organisation().await;
    let hidden = three_organisations().await;

    let of_none = replayed(&address(&none)).await;
    let callers = address_as(&hidden, TestDatabase::ROLES.callers);
    let of_hidden = replayed(&callers).await;
    none.remove().await.unwrap();
    hidden.remove().await.unwrap();

    for answer in [of_none, of_hidden] {
        assert_eq!(answer.as_ref().ok(), None);
        let refused = answer.err().unwrap();
        let (code, message, fix, details) = parts(&refused);
        assert_eq!(code, Code::Usage);
        let database = details["database"].as_str().unwrap();
        assert_eq!(details, json!({ "database": database }));
        assert_eq!(
            message,
            format!(
                "The database at `{database}` shows this login no organisation, so nothing was replayed, and nothing is said of what it holds."
            )
        );
        assert!(
            fix.starts_with("Name the database that `serve` serves on, and log in to it as the role that owns its tables,"),
            "{fix}"
        );
    }
}

/// A line that does not read stops nothing: the replay reads on, over that organisation and the next ones, and names each such line, by its organisation, its number, its card, where it names one, and its kind, beside each card that drifted.
///
/// Scenario: `acme` holds the card 1, of three lines, and the card 2, of one. The words of the card 1's second and third line are spoilt by hand, and then a line that names no card is written by hand there, of a kind that this program knows and with none of the words that the kind asks for. `beta` holds the card 1, of one line, and the card 3, of two, whose last is spoilt by hand; and the revision that the store keeps of `beta`'s card 1 is set by hand to 5. The database is replayed.
///
/// Expected behavior:
/// - it answers 3 organisations, the 2 cards whose every line reads, and all 8 lines, none newer;
/// - it names the four lines, `acme`'s 2, 3 and 5, the last with no card, and then `beta`'s 3;
/// - it names the card 1 of `beta` as drifted, and no card whose line does not read.
#[tokio::test]
async fn a_replay_names_each_line_that_does_not_read() {
    let empty = three_organisations().await;
    let (acme, beta) = (organisation("acme"), organisation("beta"));
    cards_of(&empty, &acme, &[(1, 2), (2, 0)]).await;
    cards_of(&empty, &beta, &[(1, 0), (3, 1)]).await;
    let spoilt = |seq| ByHand::Payload(seq, "swordfish".to_owned());
    let about_none = ByHand::Line {
        card: None,
        kind: "note.added".to_owned(),
        v: NonZeroU16::MIN,
    };
    for (organisation, row) in [
        (&acme, spoilt(2)),
        (&acme, spoilt(3)),
        (&acme, about_none),
        (&beta, spoilt(3)),
        (&beta, ByHand::Revision(card(1), 5)),
    ] {
        empty.write_in(organisation, row).await.unwrap();
    }

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    let unread = |organisation: &OrganisationId, seq, card| UnreadLine {
        organisation: organisation.clone(),
        seq: Seq::new(seq),
        card,
        kind: "note.added".to_owned(),
    };
    let expected = ReplayFound {
        unread: vec![
            unread(&acme, 2, Some(card(1))),
            unread(&acme, 3, Some(card(1))),
            unread(&acme, 5, None),
            unread(&beta, 3, Some(card(3))),
        ],
        ..found([3, 2, 8, 0], &[("beta", card(1))])
    };
    assert_eq!(answer.ok(), Some(expected));
}

/// An organisation whose read fails for the database's sake ends the replay, whatever was found before it, since nobody can say what the rest holds, and the refusal names it, and says that nothing is said of the others.
///
/// Scenario: `acme` and `beta` hold the card 1 each, of one line, and `acme`'s line is spoilt by hand; the number that the store keeps of `beta`'s card is taken out by hand, from a column that then holds a null which the program does not know there; and the database is replayed.
///
/// Expected behavior:
/// - it is refused `bug`, whose message says that the replay of `beta` did not run, and that the replay ended there and says nothing of the others, and does not name `acme`;
/// - its details name the database alone.
#[tokio::test]
async fn an_organisation_whose_read_fails_ends_the_replay() {
    let empty = three_organisations().await;
    for id in ["acme", "beta"] {
        cards_of(&empty, &organisation(id), &[(1, 0)]).await;
    }
    let spoilt = ByHand::Payload(1, "swordfish".to_owned());
    empty.write_in(&organisation("acme"), spoilt).await.unwrap();
    empty
        .kept(
            "ALTER TABLE cards ALTER COLUMN number DROP NOT NULL;
            UPDATE cards SET number = NULL WHERE org = 'beta'",
        )
        .await
        .unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    assert_eq!(answer.as_ref().ok(), None);
    let refused = answer.err().unwrap();
    let (code, message, _, details) = parts(&refused);
    assert_eq!(code, Code::Bug);
    let database = details["database"].as_str().unwrap();
    assert_eq!(details, json!({ "database": database }));
    assert_eq!(
        message,
        format!(
            "The replay of the organisation `beta` on the database at `{database}` did not run: The driver failed, and Postgres gave no code. The replay ended at the organisation `beta`, and says nothing of the others."
        )
    );
}

/// A card whose revision was changed by hand, beside its lines, is named by its id, and the other is not.
///
/// Scenario: two cards are created, one line each; the revision that the store keeps of the first is set by hand to 5; the database is replayed.
///
/// Expected behavior:
/// - it answers 1 organisation, 2 cards and 2 lines, none newer, and names the first card alone as drifted.
#[tokio::test]
async fn a_card_changed_by_hand_is_named_by_its_id() {
    let empty = two_cards().await;
    empty
        .write_in(&local_id().unwrap(), ByHand::Revision(card(1), 5))
        .await
        .unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    assert_eq!(
        answer.ok(),
        Some(found([1, 2, 2, 0], &[("local", card(1))]))
    );
}

/// A card whose row the store lost, its lines left, is folded and named by its id.
///
/// Scenario: two cards are created, one line each; what the store keeps of the first is removed by hand, in a transaction that passes the tables' references, and its line is left; the database is replayed.
///
/// Expected behavior:
/// - it answers 1 organisation, 2 cards and 2 lines, none newer, and names the first card alone as drifted.
#[tokio::test]
async fn a_card_whose_row_is_gone_and_whose_lines_remain_is_named_by_its_id() {
    let empty = two_cards().await;
    empty
        .write_in(&local_id().unwrap(), ByHand::Unkept(card(1)))
        .await
        .unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    assert_eq!(
        answer.ok(),
        Some(found([1, 2, 2, 0], &[("local", card(1))]))
    );
}

/// The replay needs no write: it answers on a database whose every transaction only reads, as the reading of a history is held to.
///
/// Scenario: two cards are created, one line each; the database is set so that every transaction of a new session only reads, and it is replayed, through new sessions.
///
/// Expected behavior:
/// - it answers 1 organisation, 2 cards and 2 lines, none newer, and no card that drifted.
#[tokio::test]
async fn the_replay_answers_where_every_transaction_only_reads() {
    let empty = two_cards().await;
    empty
        .kept(
            "DO $$ BEGIN
            EXECUTE format('ALTER DATABASE %I SET default_transaction_read_only = on', current_database());
            END $$",
        )
        .await
        .unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    assert_eq!(answer.ok(), Some(found([1, 2, 2, 0], &[])));
}

/// A newer program's history fits, and a card that holds its line is counted newer and refuses nothing.
///
/// Scenario: two cards are created, one line each; a migration one past the board's last is written by hand into its history, as a newer release would run it, and a line of a kind that this program does not know is written by hand on the second card; the database is replayed.
///
/// Expected behavior:
/// - it answers 1 organisation, 1 card folded, the 3 lines read, 1 card newer, and no card that drifted.
#[tokio::test]
async fn a_newer_programs_history_and_lines_are_counted_and_refuse_nothing() {
    let empty = two_cards().await;
    empty.keep_a_later_migration().await.unwrap();
    let newer = ByHand::Line {
        card: Some(card(2)),
        kind: "card.weighed".to_owned(),
        v: NonZeroU16::MIN,
    };
    empty.write_in(&local_id().unwrap(), newer).await.unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    assert_eq!(answer.ok(), Some(found([1, 1, 3, 1], &[])));
}

/// Returns the number of each of the board's migrations, in order, as the history of a database that ran them all lists them: the board's own list, so that a migration that the board adds changes no test here.
async fn the_boards() -> Vec<i64> {
    let empty = Empty::create().await.unwrap();
    let ran = empty.versions().await.unwrap();
    empty.remove().await.unwrap();
    ran
}

/// A database that keeps none of the board's history is most likely another than the program's: it is refused `usage`, naming each migration, with a fix that sends the caller to the database that `serve` serves on, and nothing is made.
///
/// Scenario: a database of no shape is replayed; then whether it holds any table is asked. The board's migrations are listed from a second database, which ran them all.
///
/// Expected behavior:
/// - the refusal is `usage`, whose message says that the database keeps none of the board's history and that each of the board's migrations has not run, by its number, the last after an `and`, and whose details name the database, the board and those numbers;
/// - its fix says to name the database that `serve` serves on, that `migrate` brings a database to the program's tables, and that `dev replay` writes nothing;
/// - the database holds no table after it.
#[tokio::test]
async fn a_database_that_keeps_no_history_of_the_boards_is_refused_and_nothing_is_made() {
    let migrations = the_boards().await;
    let (last, first) = migrations.split_last().unwrap();
    let first: Vec<String> = first.iter().map(i64::to_string).collect();
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();

    let answer = replayed(&address(&empty)).await;
    let untouched = empty
        .kept(
            "DO $$ BEGIN
            IF EXISTS (SELECT FROM pg_tables WHERE schemaname = current_schema()) THEN
                RAISE 'a table was made';
            END IF;
            END $$",
        )
        .await;
    empty.remove().await.unwrap();

    let refused = answer.err().unwrap();
    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Usage);
    assert!(
        message.ends_with(&format!(
            "keeps none of the board's history, so it is not of this program's tables: the board's migrations {} and {last} have not run on it.",
            first.join(", ")
        )),
        "{message}"
    );
    assert_eq!(details["migrations"], json!(migrations));
    assert_eq!(details["context"], "board");
    assert!(details["database"].is_string(), "{details}");
    assert_eq!(
        fix,
        "Name the database that `serve` serves on: `migrate` brings a database to the program's tables, and `dev replay` writes nothing."
    );
    assert_eq!(untouched, Ok(()));
}

/// A database whose history lacks a migration of the board's is the program's, which an earlier program brought where it is: it is refused `usage`, naming the migration, with a fix that says that `migrate` brings it to the program's tables unless it refuses it, and that `dev replay` writes nothing, and it is left as it was.
///
/// Scenario: two cards are created on a database of the board's shape, and its history is listed; the history's row of the migration 3 is taken out by hand, and the database is replayed; then its history is listed again.
///
/// Expected behavior:
/// - the refusal is `usage`, whose message says that the database is behind this program's tables and that the board's migration 3 has not run, and whose details name the database, the board and the migrations `[3]`;
/// - its fix says that this program's `migrate` brings the database to the program's tables, unless it refuses it, that its refusal then says what to do, and that `dev replay` writes nothing, and names no other database;
/// - the history still lists every migration that it listed but the 3.
#[tokio::test]
async fn a_database_whose_history_lacks_a_migration_is_the_programs_and_is_refused() {
    let empty = two_cards().await;
    let mut held = empty.versions().await.unwrap();
    held.retain(|version| *version != 3);
    empty.take_out_the_migration(3).await.unwrap();

    let answer = replayed(&address(&empty)).await;
    let after = empty.versions().await.unwrap();
    empty.remove().await.unwrap();

    let refused = answer.err().unwrap();
    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Usage);
    assert!(
        message.ends_with(
            "is behind this program's tables: the board's migration 3 has not run on it."
        ),
        "{message}"
    );
    assert_eq!(details["migrations"], json!([3]));
    assert_eq!(details["context"], "board");
    assert!(details["database"].is_string(), "{details}");
    assert_eq!(
        fix,
        "This program's `migrate` brings the database to the program's tables, unless it refuses the database, and its refusal then says what to do. `dev replay` writes nothing: run `dev replay` again once `migrate` has run on the database."
    );
    assert_eq!(after, held);
}

/// A database that keeps the board's history and none of access's, whose table lists the organisations, is behind the program's tables: it is refused `usage`, and not read.
///
/// Scenario: a database of the board's shape alone, on which access's migrations never ran, is replayed.
///
/// Expected behavior:
/// - the refusal is `usage`, whose message says that the database is behind this program's tables and that access's migrations have not run, and whose details name access, and its first migration first;
/// - its fix says that this program's `migrate` brings the database to the program's tables.
#[tokio::test]
async fn a_database_that_lacks_accesss_tables_is_behind_and_refused() {
    let empty = Empty::create().await.unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    let refused = answer.err().unwrap();
    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Usage);
    assert!(
        message.contains("is behind this program's tables: access's migrations 1, "),
        "{message}"
    );
    assert_eq!(
        (&details["context"], &details["migrations"][0]),
        (&json!("access"), &json!(1))
    );
    assert!(
        fix.starts_with("This program's `migrate` brings the database to the program's tables"),
        "{fix}"
    );
}

/// A database that cannot be reached is `away`, and its fix says to run `dev replay` again.
///
/// Scenario: a database whose socket's folder does not exist is replayed.
///
/// Expected behavior:
/// - the refusal is `away`, whose fix names `dev replay`, and whose details name the database by its socket's folder and its name.
#[tokio::test]
async fn a_replay_whose_database_cannot_be_reached_is_away_and_offered_again() {
    let refused = replayed(NOWHERE).await.err().unwrap();

    let (code, _, fix, details) = parts(&refused);
    assert_eq!(code, Code::Away);
    assert!(fix.contains("run `dev replay` again"), "{fix}");
    assert_eq!(
        details,
        json!({"database": "/firstorder-no-such-folder/firstorder"})
    );
}
