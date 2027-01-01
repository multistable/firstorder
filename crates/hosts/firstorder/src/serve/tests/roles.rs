// SPDX-License-Identifier: Apache-2.0
//! Both parts run by one program, as `up` runs them: each on a database of its own, whose statements run as that part's own database role.

use std::io::{Read as _, Write as _};
use std::sync::mpsc;

use access_application::{Store as _, Token, TokenType};
use flow_application::{LeaseNumber, hold_lease};
use flow_infrastructure::PostgresCell;
use pg::{DatabaseRoles, TestDatabase};
use tokio::sync::oneshot;

use super::{both, connected, fresh, heard};
use crate::serve::SETTINGS;

/// In a program that runs both parts, each part's statements run as its own database role: the front reads a token, which the callers' role alone may, and the engine claims the lease, which the platform's alone may, so that a part that ran as the other's role would do neither.
///
/// Scenario: both parts run on a test database that holds no organisation, the front as the tests' callers' role and the engine as their platform's; once the front listens, it is asked for the settings of `local` by a made-up token of `local`, and the program is then told to stop, which waits for its engine's first beat and for the give-back of its lease, by the program's own settings longer than a test may run, as the client waits for the front, so that a slow machine ends the test at its limit and fails no claim; the test claims the lease, and then reads a token as the platform's role, and claims a lease as the callers'.
///
/// Expected behavior:
/// - the front answers 401, that nobody is signed in: it read that no such token is kept;
/// - the test's lease is the second: the engine claimed the first;
/// - each of the last two is refused by Postgres, with its code for a right that is not held, `42501`.
#[tokio::test]
async fn each_part_of_one_program_runs_as_its_own_database_role() {
    let test = fresh().await;
    let organisation = crate::database::local_id().ok().unwrap();
    let token = Token::made(TokenType::Laptop, &organisation, &[8; 32]);
    let shown = token.written().to_owned();
    let (stop, stopped) = oneshot::channel::<()>();
    let (tell, told) = mpsc::channel();
    let client = std::thread::spawn(move || {
        let mut stream = connected(told.recv().unwrap());
        stream.set_read_timeout(None).unwrap();
        write!(
            stream,
            "GET /v1/orgs/local/settings HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nAuthorization: Bearer {shown}\r\n\r\n"
        )
        .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        stop.send(()).unwrap();
        answer
    });
    let stops = || {
        Ok(async {
            let _ = stopped.await;
        })
    };

    // The closure takes `tell`, so that a program that ends before it says where it listens ends the client's wait too.
    let ended = both(&test, SETTINGS, stops, &mut move |saying| {
        tell.send(heard(saying)).unwrap();
        true
    })
    .await;
    let answer = client.join().unwrap();
    let cell = PostgresCell::new(test.database().clone());
    let lease = hold_lease(&cell, None).await.unwrap().unwrap();
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    let [front, engine] = [callers, platform].map(|role| test.as_role(role).unwrap());
    let bound = crate::database::local(&engine).ok().unwrap();
    let read = access_infrastructure::PostgresStore::new(bound)
        .token(&token.hash())
        .await;
    let claimed = hold_lease(&PostgresCell::new(front), None).await;
    test.remove().await.unwrap();

    assert!(ended.is_ok());
    assert!(answer.starts_with("HTTP/1.1 401 "), "{answer}");
    assert!(answer.contains("not_signed_in"), "{answer}");
    let first = LeaseNumber::FIRST.get().get();
    assert_eq!(lease.number.get().get(), first + 1);
    for refused in [format!("{:?}", read.err()), format!("{:?}", claimed.err())] {
        assert!(refused.contains("42501"), "{refused}");
    }
}
