// SPDX-License-Identifier: Apache-2.0
//! `serve` with `--part`: the front and the engine, each run alone by the built program, and the two beside each other on one database, as a cell runs them.

use std::ffi::OsString;
use std::net::TcpListener;
use std::os::unix::ffi::OsStringExt;

use flow_application::{LeaseNumber, hold_lease};
use flow_infrastructure::PostgresCell;
use pg::TestDatabase;
use serde_json::{Value, json};

use super::{
    LOCAL, LOOPBACK, SAYINGS, SCHEMA, VARIABLE, asked, fresh, halted, serve, stands_by, started,
};
use crate::calls::{CARD, by, cards_of, create, http, pairs, place, read};
use crate::organisations::{made_with_token, migrated};
use crate::policy::folder;
use crate::running::Running;
use crate::schema::admitted;
use crate::served_engine::held;

/// The card that the first is linked to as its duplicate.
const OTHER: &str = "00000000-0000-4000-8000-000000000002";

/// The front alone serves the API and runs no engine: it takes no lease, and builds no forge, and so judges no token of one's, so that one which `serve` refuses keeps it from nothing.
///
/// Scenario: a test database is brought to the program's tables; `serve --part front` runs there with `FIRSTORDER_FORGE_TOKEN` set to the one byte `0xff`, which a program that runs the engine refuses as it starts; it is asked `/healthz` and `/readyz`, and then sent a request to end; last, the test claims the engine's lease.
///
/// Expected behavior:
/// - it says where it listens, both paths answer 200, and it exits 0 with nothing between that line and its answer and nothing on standard error;
/// - its answer, which the committed schema admits, prints its part and the address that it was given, and says the address that it listened on;
/// - the test's lease is the first that was ever claimed there: an engine would have claimed one, since it beats once however soon it is stopped.
#[tokio::test]
async fn the_front_alone_takes_no_lease_and_asks_for_no_forges_token() {
    let test = fresh().await;
    migrated(&test);
    let mut command = serve(&["--part", "front", "--listen", LOOPBACK]);
    command.env(cli::FORGE_TOKEN_VARIABLE, OsString::from_vec(vec![0xff]));
    test.hand_to(&mut command, VARIABLE);

    let (running, listen) = started(&mut command);
    let paths = (asked(listen, "/healthz"), asked(listen, "/readyz"));
    let (exit, answer, said, errors) = halted(running, "TERM");
    let cell = PostgresCell::new(test.database().clone());
    let lease = hold_lease(&cell, None).await.unwrap().unwrap();
    test.remove().await.unwrap();

    assert_eq!(paths, (200, 200));
    assert_eq!((said, errors), (vec![], vec![]));
    assert_eq!(exit, Some(0), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(
        answer,
        json!({
            "ok": true,
            "command": "firstorder serve",
            "args": {"part": "front", "listen": LOOPBACK},
            "result": {"listened": listen.to_string()},
            "next_actions": [],
        })
    );
    assert_eq!(lease.number, LeaseNumber::FIRST);
}

/// The engine alone listens nowhere, not at the address where `serve` listens when it is told none, and says in its first line that it beats; where another program's engine holds the lease it says that too, and then that it stands by.
///
/// Scenario: a test database is brought to the program's tables, and the address `127.0.0.1:7171` is held, by the test or by whatever holds it already; `serve --part engine` runs there, and once it holds the first lease, a second program does; the second is sent a request to end, and then the first.
///
/// Expected behavior:
/// - each says first that it beats, a line that the committed schema of what `serve` says admits, and is not refused `address_taken`; the second then says that its engine stands by;
/// - each exits 0 with no more lines but its answer and nothing on standard error: the answer, which the committed schema admits, prints its part and no address, and its result is empty.
#[tokio::test]
async fn the_engine_alone_says_that_it_beats_and_listens_nowhere() {
    let test = fresh().await;
    migrated(&test);
    // Where it is held already, by another program of this machine, it is held all the same.
    let default = TcpListener::bind("127.0.0.1:7171");

    let first = beats(&test);
    held(&test).await;
    let mut second = beats(&test);
    stands_by(&mut second);
    let ended = [halted(second, "TERM"), halted(first, "TERM")];
    drop(default);
    test.remove().await.unwrap();

    for (exit, answer, said, errors) in ended {
        assert_eq!((said, errors), (vec![], vec![]), "{answer}");
        assert_eq!(exit, Some(0), "{answer}");
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!(answer, ran());
    }
}

/// The front and the engine, run as two programs on one database, do together what one program does: a card that is created through the front, and linked there as a duplicate, is moved by the engine, and the front reads it moved.
///
/// Scenario: `local` is made on an empty test database with a first token; `serve --part front` runs there, and two cards are created through it, the first of which is linked as a duplicate of the second, and read; then `serve --part engine` runs on the same database, and is sent a request to end as soon as it says that it beats, which skips no first beat; the card is read through the front again, and the front is stopped.
///
/// Expected behavior:
/// - before the engine runs, the card is in intake, at its revision 2;
/// - the engine says that it beats and no more, not where it listens, and exits 0 with its answer and nothing on standard error;
/// - the card is then dropped, at its revision 3, which the engine's move alone made;
/// - the front exits 0, saying nothing but where it listened and its answer.
#[tokio::test]
async fn a_card_created_through_the_front_is_advanced_by_the_engine_of_another_program() {
    let test = fresh().await;
    let policy = folder("served as two programs", "OPS", "grace@example.com");
    let file = place("two programs").join("credentials.toml");
    let token = made_with_token(&test, &policy, &file);
    let mut command = serve(&["--part", "front", "--listen", LOOPBACK]);
    test.hand_to(&mut command, VARIABLE);
    let (front, listen) = started(&mut command);

    let (created, card) = create(listen, &token, "create-1", CARD, "fo", "Export the log");
    let (other, second) = create(
        listen,
        &token,
        "create-2",
        OTHER,
        "fo",
        "Export the log again",
    );
    let (linked, link) = http(
        listen,
        "POST",
        &format!("{}/{CARD}/link", cards_of(LOCAL)),
        &pairs(&by(&token, Some("link-1"))),
        &json!({
            "link": "00000000-0000-4000-8000-0000000000a1",
            "kind": "duplicate",
            "target": {"form": "card", "locator": OTHER},
        })
        .to_string(),
    );
    let (_, before) = read(listen, &token, CARD);
    let (exit, answer, said, errors) = halted(beats(&test), "TERM");
    let (_, after) = read(listen, &token, CARD);
    let (front_exit, front_answer, front_said, front_errors) = halted(front, "TERM");
    test.remove().await.unwrap();

    assert_eq!(
        (created, other, linked),
        (200, 200, 200),
        "{card} {second} {link}"
    );
    let stands = |view: &Value| {
        let view = &view["result"];
        (view["role"].clone(), view["revision"].clone())
    };
    assert_eq!(stands(&before), (json!("intake"), json!(2)), "{before}");
    assert_eq!((said, errors), (vec![], vec![]), "{answer}");
    assert_eq!((exit, answer), (Some(0), ran()));
    let moved = (json!("dropped"), json!(3));
    assert_eq!(stands(&after), moved, "{after}");
    assert_eq!(front_exit, Some(0), "{front_answer}");
    assert_eq!((front_said, front_errors), (vec![], vec![]));
}

/// Starts `serve --part engine` on `test`, and returns it once it says that it beats, on its first line, which the committed schema of what `serve` says admits. It fails the test where the program says another line first, or none in time.
fn beats(test: &TestDatabase) -> Running {
    let mut command = serve(&["--part", "engine"]);
    test.hand_to(&mut command, VARIABLE);
    let mut running = Running::reading(&mut command);
    let line = running
        .line()
        .expect("the program says that its engine beats in time");
    let said: Value = serde_json::from_str(&line).unwrap_or_default();
    assert_eq!(said, json!({"said": "beating"}), "{line}");
    assert!(admitted(SAYINGS, &said), "{line}");
    running
}

/// Returns the answer, whole, of an engine that ran alone until its stop.
fn ran() -> Value {
    json!({
        "ok": true,
        "command": "firstorder serve",
        "args": {"part": "engine"},
        "result": {},
        "next_actions": [],
    })
}
