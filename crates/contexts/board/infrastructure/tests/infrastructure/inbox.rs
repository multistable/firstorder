// SPDX-License-Identifier: Apache-2.0
//! The inbox on Postgres, held to each clause of its port's suite twice: with arrivals kept as the callers' database role and taken, and read by the cell's side, as the platform's; and with all of it as the migrations' database role, which no row rule binds. And held to what only Postgres shows: what a taken arrival keeps, which columns each database role reaches, that who tells a thing again and who takes it never wait for each other, and what a row that this program did not write reads as.

use board_ports::suite::{self, Stores, card, organisation};
use board_ports::{
    Arrival, ArrivalKind, ArrivalNumber, Cell, Failure, Inbox, KeptArrival, Store, TraceContext,
};
use firstorder_board_infrastructure::testing::{DatabaseRole, Empty, bound_to};
use jiff::Timestamp;
use sqlx::AssertSqlSafe;
use wire::flow::{AttemptNumber, AttemptRef, TurnNumber};

use crate::rule::refusal;

/// The database roles that the store is made as, one after the other, for each clause: as the first, arrivals are taken as the platform's.
const MADE_AS: [DatabaseRole; 2] = [DatabaseRole::Callers, DatabaseRole::Migrations];

/// The code of a right not held.
const NOT_HELD: &str = "42501";

/// One thing told twice is one arrival: the first stands as it was kept, and the repeat draws no number.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape for each of [`MADE_AS`].
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_arrival_told_again_is_the_one_kept_first_and_draws_no_number() {
    for role in MADE_AS {
        let empty = Empty::create_as(role).await.unwrap();
        suite::an_arrival_told_again_is_the_one_kept_first_and_draws_no_number(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// Each organisation's arrivals are numbered from 1 with none left out, and one key may name an arrival in each of two.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape for each of [`MADE_AS`].
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_organisation_numbers_its_arrivals_from_one_with_none_left_out() {
    for role in MADE_AS {
        let empty = Empty::create_as(role).await.unwrap();
        suite::each_organisation_numbers_its_arrivals_from_one_with_none_left_out(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// Of two units at once that keep arrivals of one organisation, the second waits and numbers on from the first.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape for each of [`MADE_AS`].
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_that_keeps_an_arrival_waits_and_numbers_on_from_the_first() {
    for role in MADE_AS {
        let empty = Empty::create_as(role).await.unwrap();
        suite::a_second_unit_that_keeps_an_arrival_waits_and_numbers_on_from_the_first(&empty)
            .await;
        empty.remove().await.unwrap();
    }
}

/// Arrivals are read in the order of their numbers, and each is taken once.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape for each of [`MADE_AS`].
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn arrivals_are_read_in_order_and_each_is_taken_once() {
    for role in MADE_AS {
        let empty = Empty::create_as(role).await.unwrap();
        suite::arrivals_are_read_in_order_and_each_is_taken_once(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// An arrival whose unit was dropped stands whole, and those after it are taken past it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape for each of [`MADE_AS`].
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_arrival_whose_unit_was_dropped_stands_and_the_next_is_taken_past_it() {
    for role in MADE_AS {
        let empty = Empty::create_as(role).await.unwrap();
        suite::an_arrival_whose_unit_was_dropped_stands_and_the_next_is_taken_past_it(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// The cell's side reads the number of every organisation's newest arrival.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape for each of [`MADE_AS`].
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_cells_side_reads_every_organisations_newest_arrival() {
    for role in MADE_AS {
        let empty = Empty::create_as(role).await.unwrap();
        suite::the_cells_side_reads_every_organisations_newest_arrival(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// A call of the inbox out of the unit's order is `Misused`.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape for each of [`MADE_AS`].
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_of_the_inbox_out_of_the_units_order_is_misused() {
    for role in MADE_AS {
        let empty = Empty::create_as(role).await.unwrap();
        suite::a_call_of_the_inbox_out_of_the_units_order_is_misused(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// A call of the inbox in a unit of another organisation, or of none, is `Misused`.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape for each of [`MADE_AS`].
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_of_the_inbox_in_another_organisations_unit_is_misused() {
    for role in MADE_AS {
        let empty = Empty::create_as(role).await.unwrap();
        suite::a_call_of_the_inbox_in_another_organisations_unit_is_misused(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// A taken arrival keeps its number, its kind, its key and its trace, and the time of the unit that took it, and no body.
///
/// Scenario: a claim with a trace is kept in `acme`'s inbox, and a unit that reads its time takes it; its row is read by hand.
///
/// Expected behavior:
/// - the row is the arrival 1, of the kind `claimed`, whose key says the kind, the card, the turn and the attempt, with its trace, no body and the unit's time.
#[tokio::test]
async fn a_taken_arrival_keeps_its_key_and_its_time_and_loses_its_body() {
    let empty = Empty::create().await.unwrap();
    let line = "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01";
    let traced = claim(1, TraceContext::read(line));
    keep(&empty, &[traced]).await.unwrap();
    let store = empty.taking_of(&organisation("acme"));
    let (unit, at) = store.now(store.begin().await.unwrap()).await.unwrap();
    let unit = store.take_arrival(unit, number(1)).await.unwrap();
    store.finish(unit).await.unwrap();

    let mut reading = empty.database().begin().await.unwrap();
    let row: (i64, String, String, Option<String>, Option<String>, i64) = sqlx::query_as(
        "SELECT number, kind, key, trace, body, (extract(epoch FROM taken_at) * 1000000)::bigint
        FROM inbox",
    )
    .fetch_one(reading.connection())
    .await
    .unwrap();
    drop(reading);
    empty.remove().await.unwrap();

    let key = r#"claimed ["00000000-0000-0000-0000-000000000001",1,1]"#;
    let taken_at = Timestamp::from(at).as_microsecond();
    assert_eq!(
        row,
        (
            1,
            "claimed".to_owned(),
            key.to_owned(),
            Some(line.to_owned()),
            None,
            taken_at
        )
    );
}

/// Of the inbox, the callers' database role reads which keys it holds, and nothing else, and marks no arrival taken; the platform's keeps no arrival, changes none but as a taking does, and moves no organisation's newest number, bound to the organisation or to none.
///
/// Scenario: an arrival is kept in `acme`'s inbox. In transactions bound to `acme`, the callers' role reads the keys, then each other column of the inbox, a row whole, keeps a row as taken already, empties a body and deletes the row; the platform's keeps a row, changes a key and a number, deletes the row, and makes and moves a newest number, which it moves again bound to none. Bound to none, the platform's counts the rows of the inbox.
///
/// Expected behavior:
/// - the keys are read;
/// - every other statement is refused, with the code of a right not held, `42501`;
/// - the platform's counts no row bound to none.
#[tokio::test]
async fn each_database_role_reaches_of_the_inbox_what_its_calls_need_alone() {
    let empty = Empty::create().await.unwrap();
    keep(&empty, &[claim(1, None)]).await.unwrap();
    let acme = organisation("acme");
    let callers = bound_to(empty.as_role(DatabaseRole::Callers), &acme);
    let platform = bound_to(empty.as_role(DatabaseRole::Platform), &acme);
    let keys = refusal(callers.clone(), "SELECT org, key FROM inbox".to_owned()).await;
    let mut refused = Vec::new();
    for statement in [
        "SELECT number FROM inbox",
        "SELECT kind FROM inbox",
        "SELECT body FROM inbox",
        "SELECT trace FROM inbox",
        "SELECT taken_at FROM inbox",
        "SELECT * FROM inbox",
        "INSERT INTO inbox (org, number, kind, key, taken_at) VALUES ('acme', 2, 'gone', 'k', now())",
        "UPDATE inbox SET body = NULL, taken_at = now()",
        "DELETE FROM inbox",
    ] {
        refused.push(refusal(callers.clone(), statement.to_owned()).await);
    }
    for statement in [
        "INSERT INTO inbox (org, number, kind, key, body) VALUES ('acme', 2, 'gone', 'k', '{}')",
        "UPDATE inbox SET key = 'k'",
        "UPDATE inbox SET number = 2",
        "DELETE FROM inbox",
        "INSERT INTO arrivals (org, number) VALUES ('beta', 1)",
        "UPDATE arrivals SET number = 2",
    ] {
        refused.push(refusal(platform.clone(), statement.to_owned()).await);
    }
    let mut unbound = empty.as_role(DatabaseRole::Platform).begin().await.unwrap();
    let seen: i64 = sqlx::query_scalar("SELECT count(*) FROM inbox")
        .fetch_one(unbound.connection())
        .await
        .unwrap();
    let moved = sqlx::query("UPDATE arrivals SET number = 2")
        .execute(unbound.connection())
        .await
        .unwrap_err();
    refused.push(crate::rule::code(&moved));
    drop(unbound);
    empty.remove().await.unwrap();

    assert_eq!(keys, None);
    assert_eq!(refused, vec![Some(NOT_HELD.to_owned()); 16]);
    assert_eq!(seen, 0);
}

/// The callers' database role reads the inbox's keys because keeping an arrival does: without that right, no arrival is kept, a new one either.
///
/// Scenario: on a fresh database of the board's shape, the right to read the inbox's columns `org` and `key` is taken from the callers' database role by hand, and a claim is kept in `acme`'s inbox.
///
/// Expected behavior:
/// - the keeping is `Corrupt`, with the code of a right not held, `42501`.
#[tokio::test]
async fn an_arrival_is_not_kept_without_the_right_to_read_the_inboxs_keys() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept("REVOKE SELECT (org, key) ON inbox FROM firstorder_test_callers")
        .await
        .unwrap();

    let kept = keep(&empty, &[claim(1, None)]).await;
    empty.remove().await.unwrap();

    let not_held = format!("Postgres failed with `{NOT_HELD}`.");
    assert_eq!(kept, Err(Failure::Corrupt(not_held)));
}

/// Who tells a thing again while it is being taken waits for the unit that takes it, and that unit never waits for them, though it locks the log's head after: neither meets a deadlock.
///
/// Scenario: a claim is kept in `acme`'s inbox. A unit that takes it, as the platform's database role, holds it; a unit that keeps arrivals, as the callers', tells it again with another claim; once that one waits, the first locks the head of `acme`'s log and finishes.
///
/// Expected behavior:
/// - both units are kept;
/// - the arrivals not taken are the other claim alone, numbered 2.
#[tokio::test]
async fn who_tells_an_arrival_again_waits_for_who_takes_it_and_neither_for_both() {
    let empty = Empty::create().await.unwrap();
    keep(&empty, &[claim(1, None)]).await.unwrap();
    let store = empty.taking_of(&organisation("acme"));
    let (unit, _) = store.now(store.begin().await.unwrap()).await.unwrap();
    let holding = store.take_arrival(unit, number(1)).await.unwrap();

    let again = [claim(1, None), claim(2, None)];
    let (told, taken) = empty
        .both(keep(&empty, &again), async {
            empty.waiting().await;
            let (unit, _) = store.append(holding, &[]).await?;
            store.finish(unit).await
        })
        .await;
    let first = next(&empty, None).await.unwrap();
    let second = next(&empty, Some(number(2))).await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!((told, taken), (Ok(()), Ok(())));
    assert_eq!(first.map(|kept| kept.number), Some(number(2)));
    assert_eq!(second, None);
}

/// An arrival of a kind that a newer program keeps is read whole, its kind as one that this program does not know; one whose trace is no `traceparent` is `Corrupt`.
///
/// Scenario: an arrival of the kind `unheard` is kept by hand in `acme`'s inbox, and after it one with a trace of 55 letters `x`; each is read.
///
/// Expected behavior:
/// - the first is read with its number, its body and no trace, and its kind is unknown and still says `unheard`;
/// - the second is `Corrupt`, and says what does not read.
#[tokio::test]
async fn an_arrival_of_a_newer_kind_is_read_and_one_whose_trace_does_not_read_is_corrupt() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept(
            "INSERT INTO inbox (org, number, kind, key, body, trace) VALUES
            ('acme', 1, 'unheard', 'a', '{\"of\": \"it\"}', NULL),
            ('acme', 2, 'gone', 'b', '{}', repeat('x', 55))",
        )
        .await
        .unwrap();

    let newer = next(&empty, None).await;
    let garbled = next(&empty, Some(number(1))).await;
    empty.remove().await.unwrap();

    let arrival = KeptArrival {
        number: number(1),
        kind: wire::Open::Unknown("unheard".into()),
        body: r#"{"of": "it"}"#.to_owned(),
        trace: None,
    };
    assert_eq!(newer, Ok(Some(arrival)));
    assert_eq!(
        garbled,
        Err(Failure::Corrupt(
            "The arrival 2 is kept with a trace that is no `traceparent`.".to_owned()
        ))
    );
}

/// A row of the newest numbers that does not read as its type is corrupt, whichever organisation's it is: a number of 0, which no arrival has, and an organisation whose id is none.
///
/// Scenario: for each of the two, on a fresh database of the board's shape, `acme`'s newest number is kept by hand and the row beside it; the cell's side reads them.
///
/// Expected behavior:
/// - each read is `Corrupt`, and says what does not read.
#[tokio::test]
async fn a_newest_number_that_does_not_read_as_its_type_is_corrupt() {
    let mut read = Vec::new();
    for row in ["('beta', 0)", "('No Id', 1)"] {
        let empty = Empty::create().await.unwrap();
        let mut unit = empty.database().begin().await.unwrap();
        let rows = format!("INSERT INTO arrivals (org, number) VALUES ('acme', 4), {row}");
        sqlx::query(AssertSqlSafe(rows))
            .execute(unit.connection())
            .await
            .unwrap();
        unit.finish().await.unwrap();
        read.push(empty.cell().newest_arrivals().await);
        empty.remove().await.unwrap();
    }

    let corrupt = [
        "0 is no arrival's number: a number is from 1 to 9007199254740991.",
        "`No Id` is no organisation's id: an id is a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens.",
    ];
    assert_eq!(
        read,
        corrupt.map(|sentence| Err(Failure::Corrupt(sentence.to_owned())))
    );
}

/// A trace is read from the one line `traceparent` alone.
///
/// Scenario: a line of the form is read, and then lines that are not: empty, one with a part more, one with a part too short, one with capital letters, and one with a letter that is no hexadecimal digit.
///
/// Expected behavior:
/// - the first is read, and says the line as it came;
/// - each other is none.
#[test]
fn a_trace_is_read_from_the_line_traceparent_alone() {
    let line = "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01";
    let read = TraceContext::read(line);
    let others = [
        String::new(),
        format!("{line}-00"),
        line.replacen("0a", "a", 1),
        line.to_uppercase(),
        line.replacen('f', "g", 1),
    ]
    .map(|other| TraceContext::read(&other));

    assert_eq!(read.as_ref().map(TraceContext::as_str), Some(line));
    assert_eq!(others, [const { None }; 5]);
}

/// Returns the claim of the first attempt of the card numbered `n`, with the body `{}` and `trace`.
fn claim(n: u8, trace: Option<TraceContext>) -> Arrival {
    let attempt = AttemptRef {
        card: card(n),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    };
    Arrival::of_attempt(ArrivalKind::Claimed, attempt, "{}".to_owned(), trace)
}

/// Returns the arrival's number `n`.
fn number(n: u64) -> ArrivalNumber {
    ArrivalNumber::new(n).unwrap()
}

/// Keeps `arrivals` in `acme`'s inbox, in a unit of their own, as the callers' database role.
async fn keep(empty: &Empty, arrivals: &[Arrival]) -> Result<(), Failure> {
    let store = empty.store_of(&organisation("acme"));
    let unit = store.keep_arrivals(store.begin().await?, arrivals).await?;
    store.finish(unit).await
}

/// Returns the first arrival of `acme`'s past `past` that no unit has taken, as the platform's database role reads it.
async fn next(empty: &Empty, past: Option<ArrivalNumber>) -> Result<Option<KeptArrival>, Failure> {
    let store = empty.taking_of(&organisation("acme"));
    let read = store.next_arrival(store.begin().await?, past).await?;
    Ok(read.1)
}
