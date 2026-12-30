// SPDX-License-Identifier: Apache-2.0
//! A login by a token, as the built program is asked for one by the line of each command that opens a database, and what its environment gives of it.
//!
//! No line here is given both a region and an address that is checked, since the program would then look for the identity of the machine that runs the test. What it does with an identity is held in the program's own tests, which give one.

use std::net::{SocketAddr, TcpListener};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use serde_json::{Value, json};

use crate::running::{ended, program};
use crate::serve::{LOOPBACK, VARIABLE, front, serve};

/// A database's server that ends each connection as it takes it, and counts them, so that a line that is not refused ends soon.
struct Counted {
    /// Where it listens.
    address: SocketAddr,
    /// How many connections it took.
    met: Arc<AtomicUsize>,
}

impl Counted {
    /// Starts the server, on a port of the loopback address, which stands until the test's process ends.
    fn start() -> Self {
        let listener = TcpListener::bind(LOOPBACK).unwrap();
        let address = listener.local_addr().unwrap();
        let met = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&met);
        thread::spawn(move || {
            for connection in listener.incoming() {
                count.fetch_add(1, Ordering::SeqCst);
                drop(connection);
            }
        });
        Self { address, met }
    }

    /// Returns the address of a database there, which names no way of TLS.
    fn unchecked(&self) -> String {
        format!("postgresql://keeper@{}/served", self.address)
    }

    /// Runs `command` on that database, which `FIRSTORDER_DATABASE` names, and returns the status that it exits with, its one line, and how many connections the server has taken by then.
    fn asked_by(&self, command: &mut Command) -> (Option<i32>, Value, usize) {
        let (exit, answer) = ended(command.env(VARIABLE, self.unchecked()));
        (exit, answer, self.met.load(Ordering::SeqCst))
    }
}

/// Each command that opens a database, and `serve` for each of its parts, logs in as its line says: one that asks for a token, and cannot be given one, is refused before its database is asked, so that none opens it by a way of its own.
///
/// Scenario: a line of each of the eight is run with `--database-login token` on a server that ends each connection, in an environment that names no region; and `dev replay` is then run there with no login.
///
/// Expected behavior:
/// - each of the eight exits 2, refused `usage` for the region that is not named, with a fix that says to run that command again; and the server took no connection;
/// - the last is not refused so, and the server took a connection.
#[test]
fn each_command_that_opens_a_database_logs_in_as_its_line_says() {
    let server = Counted::start();
    let no_file = "/firstorder-no-such-folder/code";
    let automating = [
        "automation",
        "create",
        "acme",
        "deploys",
        "--first-token",
        no_file,
        "--server",
        "http://127.0.0.1:7171",
    ];
    let lines = [
        ("serve", front(&["--listen", LOOPBACK])),
        ("serve", serve(&["--part", "engine"])),
        (
            "migrate",
            program(&["migrate", "--callers-role", "a", "--platform-role", "b"]),
        ),
        (
            "org create",
            program(&["org", "create", "acme", "--admin", "ada@example.com"]),
        ),
        (
            "org invite",
            program(&["org", "invite", "acme", "--code", no_file]),
        ),
        ("org list", program(&["org", "list"])),
        ("automation create", program(&automating)),
        ("dev replay", program(&["dev", "replay"])),
    ];

    for (command, mut line) in lines {
        let (exit, answer, met) = server.asked_by(line.args(["--database-login", "token"]));

        assert_eq!(met, 0, "{command} asked its database: {answer}");
        assert_eq!(
            (exit, &answer["error"]["code"]),
            (Some(2), &json!("usage")),
            "{command}: {answer}"
        );
        let message = answer["error"]["message"].as_str().unwrap();
        assert!(
            message.contains("neither `AWS_REGION` nor `AWS_DEFAULT_REGION` names one"),
            "{command}: {message}"
        );
        let fix = answer["fix"].as_str().unwrap();
        assert!(
            fix.ends_with(&format!("Then run `{command}` again.")),
            "{fix}"
        );
    }
    let (exit, answer, met) = server.asked_by(&mut program(&["dev", "replay"]));
    assert_ne!(exit, Some(2), "{answer}");
    assert!(met > 0, "{answer}");
}

/// The program reads its environment for a login by a token: the region in either of the two variables that the cloud sets, and a password beside it, which it refuses.
///
/// Scenario: `org list` is run with `--database-login token` on a server that ends each connection, at an address that names no way of TLS: with `AWS_REGION` set, with `AWS_DEFAULT_REGION` set, and with `PGPASSWORD` set to the placeholder `xxxx`.
///
/// Expected behavior:
/// - each exits 2, refused `usage`, and the server took no connection;
/// - the first two are refused for the address, which checks no server, so that the region was read;
/// - the last is refused for `PGPASSWORD`, by its name, and holds nothing of its value.
#[test]
fn a_login_by_a_token_reads_the_region_and_the_password_of_the_environment() {
    let server = Counted::start();

    for (variable, value, why) in [
        ("AWS_REGION", "eu-west-2", "`sslmode` of `verify-full`"),
        (
            "AWS_DEFAULT_REGION",
            "eu-west-2",
            "`sslmode` of `verify-full`",
        ),
        (
            "PGPASSWORD",
            "xxxx",
            "`PGPASSWORD` gives a password beside it",
        ),
    ] {
        let mut line = program(&["org", "list", "--database-login", "token"]);
        let (exit, answer, met) = server.asked_by(line.env(variable, value));

        assert_eq!(
            (exit, &answer["error"]["code"]),
            (Some(2), &json!("usage")),
            "{variable}: {answer}"
        );
        let message = answer["error"]["message"].as_str().unwrap();
        assert!(message.contains(why), "{variable}: {message}");
        assert!(!answer.to_string().contains("xxxx"), "{answer}");
        assert_eq!(met, 0, "{variable}: {answer}");
    }
}
