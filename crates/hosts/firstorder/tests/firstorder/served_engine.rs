// SPDX-License-Identifier: Apache-2.0
//! The engine that `serve` runs alone, and `up` beside its endpoints: what it says while another program's holds the lease, how its failures are told, that no word of an unread line is in its log, that it works in every organisation, and the platform's actor that it asks for in each.

use std::io::ErrorKind;
use std::net::{SocketAddr, TcpListener};
use std::str::FromStr;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use board_application::Store as _;
use board_infrastructure::PostgresStore;
use board_ports::suite::created_on;
use flow_application::{LeaseNumber, Store as _, hold_lease};
use flow_infrastructure::PostgresCell;
use flow_ports::Failure;
use pg::{Bound, TestDatabase};
use serde_json::json;
use wire::Time;
use wire::board::{ActorId, CardId, NoteAdded};
use wire::log::Event;

use crate::calls::BETA;
use crate::logged::{ENGINE, engine, logged, untimed};
use crate::organisations::made;
use crate::policy::folder;
use crate::running::WAIT;
use crate::serve::{
    LOCAL, VARIABLE, beating, engine_of, fresh, heard_out, local, signalled, stands_by, started,
    stopped, stopped_with_errors,
};
use crate::shaped::shaped;
use crate::up::{Folder, empty};

/// How long the test waits before it looks again whether the first program's engine holds the lease, or whether a program's server has ended.
const PAUSE: Duration = Duration::from_millis(10);

/// A time long past, in microseconds since the Unix epoch: the start of 2026.
const LONG_AGO: i64 = 1_767_225_600_000_000;

/// Of two programs that run an engine on one database, the engine of the one that starts first holds the lease, and the other's stands by and says so, after its first line; both stop with their answer and nothing on standard error. They leave the organisation the platform's actor that it was made with.
///
/// Scenario: `local` is made on an empty test database with a made-up policy, and a program runs its engine there; once that holds the first lease, a second program runs its own on the same database; the second and then the first are sent a request to end; last, the test asks access for the platform's actor with an id of its own.
///
/// Expected behavior:
/// - the second program says, after its first line, that its engine stands by, as the committed schema of what `serve` says admits;
/// - both exit 0 with their answer and nothing on standard error;
/// - access answers the platform's actor that `local` was made with, and not the test's id.
#[tokio::test]
async fn of_two_programs_on_one_database_the_second_stands_by() {
    let test = fresh().await;
    let policy = folder("served twice", "OPS", "grace@example.com");
    made(&test, &policy);
    let first = beating(&mut engine_of(&test));
    held(&test).await;
    let mut second = beating(&mut engine_of(&test));

    stands_by(&mut second);
    let (second_exit, second_answer) = stopped(second, "TERM");
    let (first_exit, first_answer) = stopped(first, "TERM");
    let mine = ActorId::from_str("00000000-0000-0000-0000-000000000099").unwrap();
    let platform = platform(&local(&test), mine).await;
    test.remove().await.unwrap();

    assert_eq!(second_exit, Some(0), "{second_answer}");
    assert_eq!(first_exit, Some(0), "{first_answer}");
    assert_ne!(platform, mine);
}

/// A program that is sent a request to end as soon as it listens, while another program's engine holds the lease, still says that its engine stands by, before its answer, though its first beat finds that only once its server has ended.
///
/// Scenario: `ada` runs `up`, which runs both parts, on an empty test database; once its engine holds the first lease, a unit of the test's own is fenced for that lease, and so holds the fleet's row, which every beat waits for; she then runs a second `up` on the same database, and is sent a request to end as soon as it says where it listens; once nothing listens there any more, the test finishes its unit, so that the second program's beat goes on; then the first program is sent a request to end.
///
/// Expected behavior:
/// - the second program says once, between where it listens and its answer, that its engine stands by: its first beat is not skipped, and what that beat told is said though the server had ended;
/// - both exit 0 with their answer and nothing on standard error, so that the second's beat waited for the row within its role's own wait for a lock, 5 s.
#[tokio::test]
async fn a_program_ended_as_it_starts_still_says_that_its_engine_stands_by() {
    let test = empty().await;
    let folder = Folder::repository("ended-at-once");
    let up = || {
        let mut command = folder.up("ada");
        test.hand_to(&mut command, VARIABLE);
        started(&mut command)
    };
    let (first, _) = up();
    held(&test).await;
    let board = PostgresStore::new(local(&test));
    let flow = flow_infrastructure::PostgresStore::new(local(&test));
    let unit = board.begin().await.unwrap();
    let unit = flow.fence(unit, LeaseNumber::FIRST).await.unwrap();
    let (second, second_at) = up();

    signalled(&second, "TERM");
    freed(second_at);
    board.finish(unit).await.unwrap();
    let (second_exit, second_answer, said, errors) = heard_out(second);
    let (first_exit, first_answer) = stopped(first, "TERM");
    test.remove().await.unwrap();

    // The errors come first: a beat that waited past its limit for the row says so there, and says no stand-by.
    assert_eq!(errors, Vec::<String>::new());
    assert_eq!(said, [json!({"said": "standing_by"})]);
    assert_eq!(second_exit, Some(0), "{second_answer}");
    assert_eq!(first_exit, Some(0), "{first_answer}");
}

/// A card that the engine fails to advance is told on standard error, in one log line that names its organisation, the card and the failure's code, and nowhere else, whichever organisation it is of: the engine works in each that has work, by the policy kept there, and asks access for its platform's actor there.
///
/// Scenario: `local` is made on an empty test database with a made-up policy, and an engine's lease that ran out long ago kept a due time, long past, for a card that the board does not hold, one in `beta`, which keeps no policy, and another in `local`; then a program runs its engine on it, and is sent a request to end once it beats; last, the test asks access for `beta`'s platform's actor with an id of its own.
///
/// Expected behavior:
/// - its standard error holds one log line for each, at `warn`, of the program's own target: `engine.advance` that `failed`, of the organisation and the card, each by its id, with since when the card has failed, and its time: `beta`'s with the code `board_corrupt`, since the policy of `local` does not judge it and `beta` has none, and `local`'s with the code `no_such_card`. Its first beat claims the lease and advances the cards due, which its stop waits for;
/// - access answers the platform's actor that the program kept in `beta`, and not the test's id;
/// - it exits 0 with its answer, with no line before it but sayings that the committed schema of what `serve` says admits.
#[tokio::test]
async fn a_card_that_the_engine_fails_to_advance_is_one_line_of_standard_error() {
    let test = fresh().await;
    let [theirs, ours] = ["98", "99"]
        .map(|end| CardId::from_str(&format!("00000000-0000-0000-0000-0000000000{end}")).unwrap());
    let policy = folder("served with a card due", "OPS", "grace@example.com");
    made(&test, &policy);
    due_long_ago(&test, &[(BETA, theirs), (LOCAL, ours)]).await;
    let running = beating(&mut engine_of(&test));
    let (exit, answer, errors) = stopped_with_errors(running, "TERM");
    let mine = ActorId::from_str("00000000-0000-0000-0000-000000000099").unwrap();
    let kept = platform(&within(&test, BETA), mine).await;
    test.remove().await.unwrap();

    assert_eq!(
        errors
            .iter()
            .map(|line| untimed(logged(line)))
            .collect::<Vec<_>>(),
        [
            (BETA, theirs, "board_corrupt"),
            (LOCAL, ours, "no_such_card")
        ]
        .map(|(org, card, code)| engine("engine.advance", Some(org), Some(card), code))
    );
    assert_ne!(kept, mine);
    assert_eq!(exit, Some(0), "{answer}");
}

/// By hand, the texts of two lines of the organisation `local` spoilt: its making's, which names no card, and that of the note on a card, each with a word that stands nowhere else.
const SPOILT: &str = r#"
    UPDATE events SET body = '{"id": ["swordfish"]}' WHERE org = 'local' AND kind = 'org.created';
    UPDATE events SET body = '{"text": ["swordfish"]}' WHERE org = 'local' AND kind = 'note.added';
"#;

/// No word of a line that does not read is in the engine's log, which says the line's number, its organisation and its card, where it names one, at `error`, and nothing else of it.
///
/// Scenario: `local` is made on an empty test database with a made-up policy, so that its log opens with its making and its first admin's grant, and a card is created there with a note; the texts of the making and of the note, the 1st and the 4th line, are spoilt by hand, and hold one word that stands nowhere else; then a program runs its engine on it, and is sent a request to end once it beats.
///
/// Expected behavior:
/// - its standard error holds three log lines, of the program's own target: `engine.follow`, whose outcome is `unread`, at `error`, for each of the two, the second with the card; and then, at `warn`, that the card's advance failed `board_corrupt`;
/// - the word is in none of them, nor in its answer, with which it exits 0.
#[tokio::test]
async fn no_word_of_a_line_that_does_not_read_is_in_the_engines_log() {
    let test = fresh().await;
    let policy = folder("served with an unread line", "OPS", "grace@example.com");
    made(&test, &policy);
    let card = CardId::from_str("00000000-0000-0000-0000-000000000098").unwrap();
    let note = Event::NoteAdded(NoteAdded {
        text: "Seen.".to_owned(),
        private: false,
    });
    let board = PostgresStore::new(local(&test));
    created_on(&board, &"fo".parse().unwrap(), card, 1, &[note]).await;
    test.kept(SPOILT).await.unwrap();

    let running = beating(&mut engine_of(&test));
    let (exit, answer, errors) = stopped_with_errors(running, "TERM");
    test.remove().await.unwrap();

    let written = format!("{answer} {errors:?}");
    assert!(!written.contains("swordfish"), "{written}");
    let mut lines: Vec<_> = errors.iter().map(|line| logged(line)).collect();
    let failed = lines.pop().map(untimed);
    let mut unread = [1, 4].map(|line| {
        json!({"level": "ERROR", "event": "engine.follow", "outcome": "unread", "org": LOCAL, "line": line, "target": ENGINE})
    });
    unread[1]["card"] = json!(card);
    assert_eq!(lines, unread, "{errors:?}");
    let advance = engine("engine.advance", Some(LOCAL), Some(card), "board_corrupt");
    assert_eq!(failed, Some(advance));
    assert_eq!(exit, Some(0), "{answer}");
}

/// The board's use case that gives the engine its actor keeps the platform's actor in a unit that it finishes: the first id that it is asked with stays the platform's, and a later ask, in a unit of its own, answers it, whatever id that ask brings. No organisation's making has kept one before it.
///
/// Scenario: a test database is brought to the program's tables, access's, the board's and the flow's; the use case is asked for the platform's actor with an id of the test's own, then again with another.
///
/// Expected behavior:
/// - both asks answer the first id.
#[tokio::test]
async fn the_platforms_actor_keeps_the_first_id_that_the_engines_use_case_is_asked_with() {
    let test = fresh().await;
    shaped(test.database()).await;
    let first = ActorId::from_str("00000000-0000-0000-0000-000000000001").unwrap();
    let second = ActorId::from_str("00000000-0000-0000-0000-000000000002").unwrap();

    let ours = local(&test);
    let answers = [platform(&ours, first).await, platform(&ours, second).await];
    test.remove().await.unwrap();

    assert_eq!(answers, [first, first]);
}

/// Waits, within [`WAIT`], until a unit is fenced for the first lease: until an engine holds it. It fails the test where none does in time. Each look is a unit that keeps nothing.
#[expect(
    clippy::disallowed_methods,
    reason = "the engine is waited for within one `WAIT` from the start, as every other wait on a program is bounded by `WAIT`"
)]
pub(crate) async fn held(test: &TestDatabase) {
    let board = PostgresStore::new(local(test));
    let flow = flow_infrastructure::PostgresStore::new(local(test));
    let start = Instant::now();
    // A channel that nobody sends on paces the looks.
    let (_tell, pace) = mpsc::channel::<()>();
    loop {
        let unit = board.begin().await.unwrap();
        match flow.fence(unit, LeaseNumber::FIRST).await {
            Ok(unit) => {
                board.finish(unit).await.unwrap();
                return;
            }
            Err(Failure::Superseded) => {}
            Err(failure) => panic!("the fence failed: {failure:?}"),
        }
        assert!(
            start.elapsed() < WAIT,
            "the first program's engine holds the lease in time"
        );
        let _ = pace.recv_timeout(PAUSE);
    }
}

/// Waits, within [`WAIT`], until nothing listens at `address`, where a program that was sent a request to end said that it listens: until its server has ended, since the test made no connection that the server would wait for. Each look listens there itself, for a moment, which is refused while the program does, and it connects to nothing, so that no look keeps the server from its end. It fails the test where the program still listens after that.
#[expect(
    clippy::disallowed_methods,
    reason = "the server's end is waited for within one `WAIT` from the start, as every other wait on a program is bounded by `WAIT`"
)]
fn freed(address: SocketAddr) {
    let start = Instant::now();
    // A channel that nobody sends on paces the looks.
    let (_tell, pace) = mpsc::channel::<()>();
    while let Err(error) = TcpListener::bind(address) {
        assert_eq!(error.kind(), ErrorKind::AddrInUse, "{error}");
        assert!(start.elapsed() < WAIT, "the server ends in time");
        let _ = pace.recv_timeout(PAUSE);
    }
}

/// Returns the database bound to the organisation `org`, as `serve` binds its engine's stores to one.
fn within(test: &TestDatabase, org: &str) -> Bound {
    access_infrastructure::bound(test.database().clone(), &org.parse().unwrap())
}

/// Returns the platform's actor that the board's use case answers, asked with `id`, on the board's store and access's, bound as `bound` is.
async fn platform(bound: &Bound, id: ActorId) -> ActorId {
    let board = PostgresStore::new(bound.clone());
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    board_application::platform(&board, &access, id)
        .await
        .unwrap()
}

/// Brings the test database to the program's tables, access's, the board's and the flow's, then claims the first lease at [`LONG_AGO`], which has long run out, and keeps each of `cards` due then in its organisation, fenced for that lease.
pub(crate) async fn due_long_ago(test: &TestDatabase, cards: &[(&str, CardId)]) {
    shaped(test.database()).await;
    let cell = PostgresCell::new(test.database().fixed(LONG_AGO));
    let lease = hold_lease(&cell, None).await.unwrap().unwrap();
    let then: Time = serde_json::from_value(json!("2026-01-01T00:00:00Z")).unwrap();
    for &(org, card) in cards {
        let board = PostgresStore::new(within(test, org).fixed(LONG_AGO));
        let flow = flow_infrastructure::PostgresStore::new(within(test, org));
        let unit = board.begin().await.unwrap();
        let unit = flow.fence(unit, lease.number).await.unwrap();
        let unit = flow.keep_due(unit, card, Some(then)).await.unwrap();
        board.finish(unit).await.unwrap();
    }
}
