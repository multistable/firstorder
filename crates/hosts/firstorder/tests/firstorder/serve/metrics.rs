// SPDX-License-Identifier: Apache-2.0
//! `--metrics` of `serve`, by the built program: the metrics are answered at the address that it gives and at no other, end with the front, an address that cannot be taken is refused by that flag's name before anything connects, and one that the front answers requests at before anything is opened. What they answer is held beside the router, in `src/serve/tests/metrics.rs`.

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::Command;

use pg::TestDatabase;
use serde_json::{Value, json};

use super::{LOOPBACK, SCHEMA, VARIABLE, asked, fresh, front, front_of, serve, stopped};
use crate::organisations::migrated;
use crate::running::{Running, ended};
use crate::schema::admitted;
use crate::unreached::NOWHERE;

/// How many ports a test takes in turn at most, where another program of the machine's took one between the test's letting it go and the program's taking it.
const TRIES: usize = 5;

/// Returns an address of the loopback that nothing held a moment ago: the system chose its port for a socket that is closed again. The program says nowhere where its metrics are, so a test must tell it a port.
fn let_go() -> SocketAddr {
    let socket = TcpListener::bind(LOOPBACK).unwrap();
    socket.local_addr().unwrap()
}

/// Starts the built program's front on `test`, told an address for its metrics, and returns it with the address that it says that it listens on, and that of its metrics.
fn telling(test: &TestDatabase) -> (Running, SocketAddr, SocketAddr) {
    for _ in 0..TRIES {
        let metrics = let_go();
        let mut command = front_of(test);
        command.args(["--metrics", &metrics.to_string()]);
        let mut running = Running::reading(&mut command);
        let line = running
            .line()
            .expect("the program says where it listens in time");
        let said: Value = serde_json::from_str(&line).unwrap_or_default();
        if said["error"]["code"] == "address_taken" {
            continue;
        }
        assert_eq!(said["said"], "listening", "{line}");
        let listen = said["address"].as_str().unwrap().parse().unwrap();
        return (running, listen, metrics);
    }
    panic!("each port that the test let go was taken by another program");
}

/// The front answers its metrics at the address that `--metrics` gives and never where it listens, answers nothing else there, and ends both as it stops; its answer says where it listened alone.
///
/// Scenario: the program's front serves on a test database of its tables, listening on a port that the system chooses, and told another for its metrics; `/metrics`, `/healthz` and an endpoint's path are asked for at both addresses; it is then sent a request to end.
///
/// Expected behavior:
/// - at the metrics' address, `/metrics` answers 200, and the two others 404;
/// - where it listens, `/metrics` answers 422, as any path does that no endpoint holds, `/healthz` 200, and the endpoint 401, since no token is shown;
/// - it exits 0, with an answer that the committed schema admits, whose arguments hold the address of the metrics as it was given, and whose result is the address that it listened on alone;
/// - nothing listens at the metrics' address then.
#[tokio::test]
async fn the_front_answers_its_metrics_at_their_own_address_and_never_where_it_listens() {
    let test = fresh().await;
    migrated(&test);

    let (running, listen, metrics) = telling(&test);
    let paths = ["/metrics", "/healthz", "/v1/orgs/acme/settings"];
    let answers = [metrics, listen].map(|address| paths.map(|path| asked(address, path)));
    let (exit, answer) = stopped(running, "TERM");
    test.remove().await.unwrap();

    assert_eq!(answers, [[200, 404, 404], [422, 200, 401]]);
    assert_eq!(exit, Some(0), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    let args = json!({"part": "front", "listen": LOOPBACK, "metrics": metrics.to_string()});
    assert_eq!(answer["args"], args);
    assert_eq!(answer["result"], json!({"listened": listen.to_string()}));
    assert!(TcpStream::connect(metrics).is_err());
}

/// Runs `command`, which runs `serve` for its front, on a database at an address that cannot be reached, and returns the status that it exits with and its answer, which the committed schema admits.
fn refused(mut command: Command) -> (Option<i32>, Value) {
    command.env(VARIABLE, NOWHERE);
    let (exit, answer) = ended(&mut command);
    assert!(admitted(SCHEMA, &answer), "{answer}");
    (exit, answer)
}

/// An address of the metrics that another program holds is refused `address_taken` before anything connects, by the name of the flag that gave it.
///
/// Scenario: the test holds an address of the loopback, and the program is told it for its metrics, its database named by an address that cannot be reached.
///
/// Expected behavior:
/// - it exits 4 with one line: the refusal `address_taken`, not to be tried again as it was sent, and not `away`, since it listens before it connects;
/// - its message names `--metrics` and the address, and says that another program holds it or this one does; its fix names `--metrics`, and says how its address is written; and its details give the address, under `metrics`.
#[test]
fn an_address_of_the_metrics_that_is_held_is_refused_by_its_flag_before_anything_connects() {
    let held = TcpListener::bind(LOOPBACK).unwrap();
    let taken = held.local_addr().unwrap().to_string();

    let (exit, answer) = refused(front(&["--listen", LOOPBACK, "--metrics", &taken]));

    let refusal = json!({
        "code": "address_taken",
        "class": "conflict",
        "message": format!("The address that `--metrics` gives, `{taken}`, is held already: by another program, or by this one, where the two addresses that its line gives are one to the system."),
        "retryable": false,
        "details": {"metrics": taken},
    });
    let fix = "Give `--metrics` an address that nothing holds, written `<IP address>:<port from 1>`, or stop the program that holds this one.";
    assert_eq!(exit, Some(4), "{answer}");
    assert_eq!((&answer["error"], &answer["fix"]), (&refusal, &json!(fix)));
}

/// One address and port both for the requests and for the metrics is refused as what the line gets wrong, before anything is opened and before the want of a key is told, whether the line gives `--listen` or leaves it to its default: each needs a port of its own.
///
/// Scenario: the test holds an address of the loopback, and the program is told it both to listen on and for its metrics; then the program, given no key to sign with, is told, for its metrics alone, the address that it listens on where no line says; its database is named each time by an address that cannot be reached.
///
/// Expected behavior:
/// - each exits 2 with one line, the refusal `usage`: not `address_taken`, though the test holds the first address, and not `away`;
/// - its message gives the address and says that each needs a port of its own; its fix names both flags and the default of `--listen`; its details name `--metrics`, under `argument`; and its arguments give the address twice.
#[test]
fn one_address_for_the_requests_and_the_metrics_is_refused_before_anything_is_opened() {
    let held = TcpListener::bind(LOOPBACK).unwrap();
    let taken = held.local_addr().unwrap().to_string();
    let default = "127.0.0.1:7171";

    let given = refused(front(&["--listen", &taken, "--metrics", &taken]));
    let left = refused(serve(&["--part", "front", "--metrics", default]));

    for (address, (exit, answer)) in [(taken.as_str(), given), (default, left)] {
        let refusal = json!({
            "code": "usage",
            "class": "usage",
            "message": format!("The front would answer requests and its metrics at one address, `{address}`, and each needs a port of its own."),
            "retryable": false,
            "details": {"argument": "--metrics"},
        });
        let fix = "Give `--metrics` another port than that of `--listen`, which is `127.0.0.1:7171` where the line leaves it out.";
        let args = json!({"part": "front", "listen": address, "metrics": address});
        assert_eq!(exit, Some(2), "{answer}");
        assert_eq!((&answer["error"], &answer["fix"]), (&refusal, &json!(fix)));
        assert_eq!(answer["args"], args);
    }
}

/// An address of the metrics that is not this machine's is refused `usage` before anything connects, with the system's own words and a fix that names `--metrics`.
///
/// Scenario: the program is told, for its metrics, an address of a network kept for documentation, `192.0.2.1`, its database named by an address that cannot be reached.
///
/// Expected behavior:
/// - it exits 2 with one line, the refusal `usage`, whose message names the address and gives the system's words after it;
/// - its fix names `--metrics` and says how its address is written, and its details give the address, under `metrics`.
#[test]
fn an_address_of_the_metrics_that_is_not_this_machines_is_usage() {
    let (exit, answer) = refused(front(&[
        "--listen",
        LOOPBACK,
        "--metrics",
        "192.0.2.1:7172",
    ]));

    assert_eq!(exit, Some(2), "{answer}");
    assert_eq!(answer["error"]["code"], "usage");
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with("The address `192.0.2.1:7172` cannot be listened on: "),
        "{message}"
    );
    assert_eq!(
        answer["fix"],
        "Give `--metrics` an address of this machine, written `<IP address>:<port from 1>`, with a port that its user may take."
    );
    assert_eq!(
        answer["error"]["details"],
        json!({"metrics": "192.0.2.1:7172"})
    );
}
