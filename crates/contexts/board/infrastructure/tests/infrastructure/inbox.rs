// SPDX-License-Identifier: Apache-2.0
//! The inbox on Postgres, held to its port's suite in [`clauses`], and here to what only Postgres shows: what a taken arrival keeps, which columns each database role reaches, that who tells a thing again and who takes it never wait for each other, and what a row that this program did not write reads as; with what the port's own values say of an arrival's kind and key.

use board_ports::suite::{Stores, card, organisation};
use board_ports::{
    Arrival, ArrivalKind, ArrivalNumber, Cell, Failure, Inbox, KeptArrival, Store, TraceContext,
};
use firstorder_board_infrastructure::testing::{DatabaseRole, Empty, bound_to};
use jiff::Timestamp;
use pg::{Failure as Postgres, TestDatabase};
use sqlx::AssertSqlSafe;
use wire::Sample as _;
use wire::access::ConsentArrival;
use wire::flow::{Arrived, AttemptArrival, AttemptNumber, ClaimedArrival, TurnNumber};
use wire::landing::DeliveryArrival;

use crate::rule::refusal;

/// The suite's clauses.
mod clauses;

/// The code of a right not held.
const NOT_HELD: &str = "42501";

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

/// Of the inbox, the callers' database role reads which keys it holds, and nothing else, and marks no arrival taken; the platform's keeps no arrival, changes of one its body and its time alone, and moves no organisation's newest number, bound to the organisation or to none.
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
    refused.push(Some(TestDatabase::code(&Postgres::of(&moved))));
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
/// - each read is `Corrupt`, and says what does not read, and of the number 0 that it is `beta`'s.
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
        "The newest arrival of the organisation `beta`, 0, is no arrival's number.",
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

/// Every kind of arrival is the kind of something that an arrival tells, whose body, read as that kind's, is it again; and a body that does not hold what a kind needs is not read as that kind's.
///
/// Scenario: each sample of what an arrival tells is asked for its kind, and the body that it writes is read as the kind's, as `{}` is; and a delivery's body is read as a gone attempt's.
///
/// Expected behavior:
/// - each is read back as it was;
/// - the kinds met are the seven that the program knows, in their order;
/// - `{}` is no kind's body, and a delivery's body tells nothing of an attempt.
#[test]
fn every_kind_of_arrival_is_the_kind_of_what_one_tells() {
    let mut met = Vec::new();
    for arrived in Arrived::samples() {
        let kind = ArrivalKind::of(&arrived);

        let read = kind.arrived(&arrived.body());

        assert_eq!(read.unwrap(), arrived);
        assert!(kind.arrived("{}").is_err(), "{kind}");
        if !met.contains(&kind) {
            met.push(kind);
        }
    }
    let delivery = Arrived::Delivery(DeliveryArrival::samples().remove(0)).body();
    assert_eq!(met, ArrivalKind::ALL);
    assert!(ArrivalKind::Gone.arrived(&delivery).is_err());
}

/// What is told of an attempt gives its arrival all that it holds: its kind, the key that names that kind and the attempt, and its body.
///
/// Scenario: an arrival is made of each sample of what is told of an attempt, two of one that has ended, two of one that is gone, two of a return and one of each other kind; each is of the attempt 2 of the turn 1 of the card 1.
///
/// Expected behavior:
/// - each has the kind of what it tells, a key of that kind's name and the attempt, and the body that what it tells writes, and no trace;
/// - two that tell one kind of thing with other bodies have one key.
#[test]
fn an_attempts_arrival_is_known_by_its_kind_and_its_attempt() {
    let mut keys = Vec::new();
    for arrived in Arrived::samples() {
        let (kind, body) = (ArrivalKind::of(&arrived), arrived.body());
        let told = match arrived {
            Arrived::Attempt(told) => told,
            Arrived::Delivery(_) | Arrived::Consent(_) => continue,
        };

        let arrival = Arrival::of_attempt(told, None);

        assert_eq!((arrival.kind(), arrival.body()), (kind, body.as_str()));
        assert_eq!(arrival.trace(), None);
        keys.push(arrival.key().to_owned());
    }
    let named = [
        "claimed", "started", "ended", "ended", "gone", "gone", "return", "return",
    ]
    .map(|kind| format!(r#"{kind} ["00000000-0000-0000-0000-000000000001",1,2]"#));
    assert_eq!(keys, named);
}

/// A delivery's arrival is of the kind `delivery`, under the key of the id that the forge gave it, and holds its event and its body; one whose id is empty, or longer than a key holds, is none.
///
/// Scenario: an arrival is made of a delivery with the id `7a1c`; of one with the empty id; and of two whose ids are 246 and 247 letters long.
///
/// Expected behavior:
/// - the first has the key `delivery 7a1c` and the kind `delivery`, and its body is the JSON of the event and the body;
/// - the second is none; the third has a key of 255 characters, and the fourth, which would have one of 256, is none.
#[test]
fn a_deliverys_arrival_is_known_by_the_forges_id_alone() {
    let of = |id: &str| Arrival::of_delivery(id, DeliveryArrival::samples().remove(0), None);

    let arrival = of("7a1c").unwrap();
    let longest = of(&"i".repeat(246));
    let others = [of(""), of(&"i".repeat(247))];

    assert_eq!(arrival.key(), "delivery 7a1c");
    assert_eq!(arrival.kind(), ArrivalKind::Delivery);
    assert_eq!(
        arrival.body(),
        r#"{"event":"pull_request","body":"{\"action\":\"opened\"}"}"#
    );
    assert_eq!(longest.map(|arrival| arrival.key().len()), Some(255));
    assert_eq!(others, [None, None]);
}

/// A consent's arrival is of the kind `consent`, under the key of the consent's id, and names the consent in its body, which holds nothing else of it.
///
/// Scenario: an arrival is made of the consent 1.
///
/// Expected behavior:
/// - its key is `consent` and the consent's id, its kind `consent`, and its body the JSON of that id under `consent`; and it has no trace.
#[test]
fn a_consents_arrival_is_known_by_the_consents_id() {
    let arrival = Arrival::of_consent(ConsentArrival::samples().remove(0), None);

    let id = "00000000-0000-0000-0000-000000000001";
    assert_eq!(arrival.key(), format!("consent {id}"));
    assert_eq!(arrival.kind(), ArrivalKind::Consent);
    assert_eq!(arrival.body(), format!(r#"{{"consent":"{id}"}}"#));
    assert_eq!(arrival.trace(), None);
}

/// Returns the claim of the first attempt of the card numbered `n` by the pool `main`, with `trace`.
fn claim(n: u8, trace: Option<TraceContext>) -> Arrival {
    let told = ClaimedArrival {
        card: card(n),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
        pool: "main".parse().unwrap(),
        runner: "one".parse().unwrap(),
    };
    Arrival::of_attempt(AttemptArrival::Claimed(told), trace)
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
