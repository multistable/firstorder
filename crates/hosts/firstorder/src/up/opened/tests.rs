// SPDX-License-Identifier: Apache-2.0
//! Where `up` makes an opening and where it makes none, as no run of the built program can show it: at an address that no `up` listens on, and by the time of the database. What the address then does is held by the built program's tests.

use std::net::SocketAddr;

use access_application::SignIns as _;
use board_application::Store as _;
use cli::Asked;
use firstorder_http::PublicAddress;
use jiff::SignedDuration;
use pg::{Address, TestDatabase};
use wire::{Code, Open, OpenAt, Saying, Time};

use super::{Output, opened};
use crate::database::{local, local_id};
use crate::refused::parts;
use crate::up::{administered, prepared};

/// The address that a refusal names the test database by.
const SHOWN: &str = "postgresql://keeper@db.example/firstorder";

/// Makes a test database that holds the organisation of `up`, of which `ada` is the admin, as `up` leaves it before it opens its pages; and returns it with whom she asked for.
async fn made() -> (TestDatabase, Asked) {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    let asked = Asked {
        id: local_id().ok().unwrap(),
        admin: "ada@localhost".parse().unwrap(),
    };
    let (database, shown) = (test.database(), Address::read(SHOWN).unwrap());
    let brought = prepared(database, TestDatabase::ROLES, &shown, "up").await;
    brought.ok().unwrap();
    let made = administered(database, &asked, &shown, "up").await;
    made.ok().unwrap();
    (test, asked)
}

/// Returns the time of a unit that begins on `test`.
async fn now(test: &TestDatabase) -> Time {
    let bound = local(test.database()).ok().unwrap();
    let board = board_infrastructure::PostgresStore::new(bound.clone());
    let access = access_infrastructure::PostgresStore::new(bound);
    let unit = board.begin().await.unwrap();
    access.now(unit).await.unwrap().1
}

/// Returns what `saying`, a line of an `up`, says of where its person signs in, and fails the test where it says another thing.
pub(in crate::up) fn opens(saying: &Saying) -> &OpenAt {
    match saying {
        Saying::Opens(at) => at,
        Saying::Listening {
            address: _,
            whom: _,
        }
        | Saying::Beating
        | Saying::StandingBy
        | Saying::Step(_)
        | Saying::Registered {
            organisation: _,
            pool: _,
            namespace: _,
            runner: _,
        } => {
            panic!("the line says another thing than where its person signs in: {saying:?}")
        }
    }
}

/// An address that another machine may reach makes no opening, though a terminal reads what the program says: its code, and the cookie that it gives, would cross a network in the clear.
///
/// Scenario: the opening of an `up` is asked for at a terminal, at every address of the machine, at one of a private network and at the same by IPv6; and then at the loopback, by each of its two addresses.
///
/// Expected behavior:
/// - each of the first three is refused `bug`;
/// - each of the loopback's says an address of its own.
#[tokio::test]
async fn an_up_that_another_machine_may_reach_makes_no_opening() {
    let (test, asked) = made().await;
    let shown = Address::read(SHOWN).unwrap();
    let mut answers = Vec::new();
    for listened in [
        "0.0.0.0:54321",
        "192.0.2.7:54321",
        "[2001:db8::7]:54321",
        "127.0.0.1:54321",
        "[::1]:54321",
    ] {
        let listened: SocketAddr = listened.parse().unwrap();
        let bound = local(test.database()).ok().unwrap();
        let answer = opened(bound, &asked, listened, Output::Terminal, &shown, "up").await;
        answers.push(
            answer
                .map(|(_, saying)| saying)
                .map_err(|refused| parts(&refused).0),
        );
    }
    test.remove().await.unwrap();

    let [far @ .., four, six] = answers.as_slice() else {
        panic!("five answers");
    };
    for answer in far {
        assert_eq!(answer, &Err(Open::Known(Code::Bug)));
    }
    for (answer, at) in [
        (four, "http://127.0.0.1:54321/"),
        (six, "http://[::1]:54321/"),
    ] {
        let saying = answer.as_ref().unwrap().as_ref().unwrap();
        assert!(opens(saying).address.starts_with(at), "at {at}");
    }
}

/// An opening is made, and said, only where a terminal reads what the program says, and ends a minute after it was made, by the database's time.
///
/// Scenario: the opening of an `up` is asked for where a terminal reads its lines, and where none does; the time of the database is read before the first and after it.
///
/// Expected behavior:
/// - at the terminal, a line says an address, and that it ends 60 s after a time between the two; the opening that is kept ends then;
/// - where none reads, no line is said and none is kept;
/// - both reach the program at one address, with the cookie of that port.
#[tokio::test]
async fn an_opening_is_made_where_a_terminal_reads_alone() {
    let (test, asked) = made().await;
    let shown = Address::read(SHOWN).unwrap();
    let listened: SocketAddr = "127.0.0.1:54321".parse().unwrap();
    let bound = local(test.database()).ok().unwrap();
    let apart = bound.clone();

    let before = now(&test).await;
    let read = opened(bound, &asked, listened, Output::Terminal, &shown, "up").await;
    let after = now(&test).await;
    let unread = opened(apart, &asked, listened, Output::Elsewhere, &shown, "up").await;
    test.remove().await.unwrap();

    let own = PublicAddress::of_this_machine(listened).unwrap();
    let (read, saying) = read.ok().unwrap();
    let ends = opens(&saying.unwrap()).ends;
    let minute = SignedDuration::from_secs(60);
    let [first, last] = [before, after].map(|at| jiff::Timestamp::from(at) + minute);
    let at = jiff::Timestamp::from(ends);
    assert!(first <= at && at <= last, "{first} {at} {last}");
    assert_eq!(read.public(), &own);
    assert_eq!(read.into_opens().once.map(|once| once.ends()), Some(ends));
    let (unread, saying) = unread.ok().unwrap();
    assert_eq!(saying, None);
    assert_eq!(unread.public(), &own);
    assert!(unread.into_opens().once.is_none());
}
