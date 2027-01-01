// SPDX-License-Identifier: Apache-2.0
//! `doctor` of a server that is there and is not well: one whose Postgres was stopped while it served, asked by the built program; and one that takes a call and never answers it, a listener of the test's own, asked in the test's own process, since the built program waits for it far longer than a test may run. Beside them, asked in the test's own process too, one whose name is not found, so that nobody is there.

use std::net::{Ipv4Addr, TcpListener};
use std::time::Duration;

use cli::Program;
use cli::testing::{answered, next_lines, program};
use client::{CALL, Filed, Http, found};
use pg::{Address, TestDatabase};
use serde_json::{Value, json};
use tokio::io::copy_bidirectional;
use tokio::net::TcpStream;
use tokio::task::JoinSet;
use wire::{Credentials, CredentialsFile};

use super::{SCHEMA, levels};
use crate::calls::served;
use crate::cards::served::commanding;
use crate::handed::{address, address_as};
use crate::policy::folder;
use crate::running::ended;
use crate::schema::admitted;
use crate::serve::{VARIABLE, fresh};

/// A way to the tests' Postgres through a port of this machine, which hands on what each side says. Once it is shut, that port refuses every connection, as the port of a Postgres that was stopped does, and the tests' own Postgres runs on.
struct Way {
    /// Its port.
    port: u16,
    /// What takes its connections, and hands on what each says.
    task: JoinSet<()>,
}

impl Way {
    /// Opens the way to the server that holds `test`.
    async fn to(test: &TestDatabase) -> Self {
        let behind = Address::read(&address(test)).unwrap().login().unwrap();
        let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0));
        let listener = listener.await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut task = JoinSet::new();
        task.spawn(async move {
            let mut connections = JoinSet::new();
            while let Ok((mut client, _)) = listener.accept().await {
                let behind = (behind.host.clone(), behind.port);
                connections.spawn(async move {
                    if let Ok(mut server) = TcpStream::connect(behind).await {
                        let _ = copy_bidirectional(&mut client, &mut server).await;
                    }
                });
            }
        });
        Self { port, task }
    }

    /// Returns the address of `test` by this way, as the tests' callers' database role.
    fn address(&self, test: &TestDatabase) -> String {
        let address = address_as(test, TestDatabase::ROLES.callers);
        let (login, place) = address.rsplit_once('@').unwrap();
        let (_, name) = place.split_once('/').unwrap();
        format!("{login}@127.0.0.1:{}/{name}", self.port)
    }

    /// Shuts the way: its port is listened on no more, and each connection through it is ended.
    async fn shut(mut self) {
        self.task.shutdown().await;
    }
}

/// A server whose Postgres was stopped is told as one that answers and does not reach its database, and never as one that is not there, though each connection that it then tries is refused, and it tries them for longer than any client waits.
///
/// Scenario: the front serves the organisation `local`, made on an empty test database with a first token, and reaches that database through a port that the test opened; the test shuts that port, so that it refuses every connection; `doctor` is then run with that token.
///
/// Expected behavior:
/// - it exits 6 `not_well`, in an answer that the committed schema of `doctor` admits, the server at `fail` and the credential at `not_known`;
/// - the server's line is about the address that was called, and says that the server answers there and does not reach its database;
/// - the credential's says that it was not asked about, and why;
/// - its fix is to ask whoever runs the server to look at its database, and `up` is not offered.
#[tokio::test(flavor = "multi_thread")]
async fn a_server_whose_postgres_was_stopped_is_told_as_one_that_answers() {
    let test = fresh().await;
    let policy = folder("doctor stopped", "OPS", "grace@example.com");
    let way = Way::to(&test).await;
    let through = way.address(&test);
    let server = served(&test, &policy, "doctor-stopped", &[(VARIABLE, &through)]);

    way.shut().await;
    let (exit, said) = ended(&mut commanding(&server, &["doctor"]));
    let called = format!("http://{}", server.listen);
    drop(server);
    test.remove().await.unwrap();

    assert!(admitted(SCHEMA, &said), "{said}");
    assert_eq!(
        (exit, &said["error"]["code"]),
        (Some(6), &json!("not_well"))
    );
    assert_eq!(
        levels(&said),
        [("server", "fail"), ("credential", "not_known")]
    );
    let line = |check: usize| &said["error"]["details"]["checks"][check]["lines"][0];
    assert_eq!(line(0)["about"], json!(called));
    assert_eq!(
        line(0)["says"],
        json!(format!(
            "The server at `{called}` answers, and does not reach its database. Whoever runs it has to look."
        ))
    );
    assert_eq!(
        line(1)["says"],
        json!(
            "Credential was not asked about, since the server looks it up in the database that it does not reach. That is no sign that all is well."
        )
    );
    assert_eq!(
        said["fix"],
        json!("Ask whoever runs the server to look at its database.")
    );
    assert_eq!(next_lines(&said), ["firstorder describe"]);
}

/// A server that takes a call and never answers it is told as one that did not answer in time, and never as one that is not there, which `up` would mend.
///
/// Scenario: `doctor --check server` runs in the test's own process, by the client's transport over HTTP with a bound of 200 ms, against a listener that takes connections and never answers, at the address that a credentials file holds with a token of the organisation `local`, as `up` writes one.
///
/// Expected behavior:
/// - it exits 6 `not_well`, its one line at `fail`, which is about that address and says that the server did not answer in the seconds of the bound;
/// - its fix is to ask whoever runs the server, and names the file that holds the address;
/// - `up` is not offered, nor in the line.
#[test]
fn a_server_that_never_answers_is_told_by_the_time_that_it_was_given() {
    let deaf = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", deaf.local_addr().unwrap());
    let file = Filed::Read {
        path: "/home/ada/.config/firstorder/credentials.toml".to_owned(),
        credentials: CredentialsFile {
            first: Credentials {
                url: address.clone(),
                token: "fo_laptop_local_xxxx".to_owned(),
            },
            others: Vec::new(),
        },
    };
    let called = found(None, None, || file);
    let transport = Http::new(called, Duration::from_millis(200));
    let program = Program {
        transport: &transport,
        ..program()
    };

    let (exit, line) = answered(&program, "doctor --check server", std::io::empty()).unwrap();

    drop(deaf);
    let said: Value = serde_json::from_str(&line).unwrap();
    assert_eq!((exit, &said["error"]["code"]), (6, &json!("not_well")));
    assert_eq!(
        said["error"]["details"]["checks"][0]["lines"],
        json!([{
            "level": "fail",
            "about": address,
            "says": format!("The server at `{address}` did not answer in 0.2 seconds."),
        }])
    );
    assert_eq!(
        said["fix"],
        json!(
            "Ask whoever runs the server why it does not answer, and whether the address that the credentials file at `/home/ada/.config/firstorder/credentials.toml` holds is still its own."
        )
    );
    assert_eq!(next_lines(&said), ["firstorder describe"]);
}

/// A server whose name is not found is told as one that is not there, with the fix to look at its address, and never as one that may answer later, since the same line would meet the same again.
///
/// Scenario: `doctor` runs in the test's own process, by the client's transport over HTTP with the program's own bound, where the two variables name a token of the organisation `acme` and an address of a name under `.invalid`, which the internet's own rules give to nobody.
///
/// Expected behavior:
/// - it exits 6 `not_well`, in an answer that the committed schema of `doctor` admits, the server at `fail` and the credential at `not_known`;
/// - the server's line is about that address, says that nothing answers there, and names no command;
/// - its fix is to ask whoever runs the server whether it is up, and whether the address that `FIRSTORDER_URL` holds is still its own; and neither `up` nor the same line again is offered.
#[test]
fn a_server_whose_name_is_not_found_is_told_as_one_that_is_not_there() {
    let address = "https://board.invalid";
    let token = "fo_laptop_acme_xxxx";
    let called = found(Some(address.into()), Some(token.into()), || {
        Filed::Missing(None)
    });
    // No call gets as far as a certificate, so none is believed, and the machine's store is not read.
    let transport = Http::believing(called, CALL, b"");
    let program = Program {
        transport: &transport,
        ..program()
    };

    let (exit, line) = answered(&program, "doctor", std::io::empty()).unwrap();

    let said: Value = serde_json::from_str(&line).unwrap();
    assert!(admitted(SCHEMA, &said), "{said}");
    assert_eq!((exit, &said["error"]["code"]), (6, &json!("not_well")));
    assert_eq!(
        levels(&said),
        [("server", "fail"), ("credential", "not_known")]
    );
    assert_eq!(
        said["error"]["details"]["checks"][0]["lines"],
        json!([{
            "level": "fail",
            "about": address,
            "says": format!("Nothing answers at `{address}`."),
        }])
    );
    let fix = said["fix"].as_str().unwrap();
    assert!(
        fix.starts_with("Ask whoever runs the server whether it is up, and whether the address that `FIRSTORDER_URL` holds is still its own."),
        "{fix}"
    );
    assert_eq!(next_lines(&said), ["firstorder describe"]);
}
