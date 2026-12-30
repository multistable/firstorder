// SPDX-License-Identifier: Apache-2.0
//! A server of the build, started and ended by its caller: how it is reached, how its text sorts, what it holds while it runs and what it leaves.

use std::fs::{self, File};
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::process::{Command, Output, Stdio};

use pg::{Address, Database, DatabaseRoles, TestDatabase};
use postgres_server::Server;

use crate::place::{KEPT, Place, build, fits, opened};
use crate::shaped::shaped;

/// The name of the server's socket in its folder.
const SOCKET: &str = ".s.PGSQL.5432";

/// Returns who may open the socket of `place`'s server, as the bits of its mode.
fn socket_mode(place: &Place) -> u32 {
    let socket = place.folders().socket.join(SOCKET);
    fs::metadata(socket).unwrap().permissions().mode() & 0o777
}

/// A first start makes a cluster and answers with an address at which its server is reached, on a socket and on no port.
///
/// Scenario: an empty folder; a server is started in it, and the database at its address is opened and brought to the program's tables.
///
/// Expected behavior:
/// - the build says that it is Postgres 17.11;
/// - the database keeps the tables;
/// - the server names its cluster by the whole path, with links resolved, the socket's folder as it was given, and no address that it listens on;
/// - the socket is open to this user alone.
#[tokio::test]
async fn a_first_start_is_reached_by_its_address_and_on_no_port() {
    let place = Place::new();
    let version = Command::new(build().join("bin/postgres"))
        .arg("--version")
        .output()
        .unwrap();
    let version = String::from_utf8(version.stdout).unwrap();
    assert_eq!(version.trim(), "postgres (PostgreSQL) 17.11");

    let server = Server::start(place.folders()).unwrap();
    let database = opened(server.address()).await;
    shaped(&database).await;

    assert_eq!(fits(&database).await, KEPT);
    let named = place.named();
    let cluster = place.cluster().canonicalize().unwrap();
    assert_eq!(named[1], cluster.display().to_string());
    assert_eq!(named[4], place.folders().socket.display().to_string());
    assert_eq!(named[5], "", "{named:?}");
    assert_eq!(socket_mode(&place), 0o700);
}

/// What was written is there after a stop and a start, and nothing of the first server is left between the two.
///
/// Scenario: a server's database is brought to the program's tables, and the server is dropped; then a server is started in the same folders.
///
/// Expected behavior:
/// - once the first is dropped, no process holds the server's lock, the cluster names no server, and the socket folder is empty;
/// - the second's database keeps the tables.
#[tokio::test]
async fn a_stop_and_a_start_keep_what_was_written() {
    let place = Place::new();
    let first = Server::start(place.folders()).unwrap();
    shaped(&opened(first.address()).await).await;

    drop(first);

    assert!(!place.is_served());
    assert!(!place.cluster().join("postmaster.pid").exists());
    assert_eq!(place.sockets(), [""; 0]);
    let second = Server::start(place.folders()).unwrap();
    assert_eq!(fits(&opened(second.address()).await).await, KEPT);
}

/// Runs the statement `statement`, of one line, over the cluster of `place`, by the build's server in its mode for one user, which takes no connection, and returns what it said.
fn answered(place: &Place, statement: &str) -> Output {
    let mut server = Command::new(build().join("bin/postgres"))
        .args(["--single", "-D"])
        .arg(place.cluster())
        .arg("postgres")
        .env_clear()
        .env("LC_ALL", "C")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The server reads to the end of its input, which comes as this end of it is dropped.
    let mut input = server.stdin.take().unwrap();
    writeln!(input, "{statement}").unwrap();
    drop(input);
    server.wait_with_output().unwrap()
}

/// A cluster's text sorts by the number of each character, and its letters past ASCII have their capitals, on every platform; and a server that was dropped left nothing to recover.
///
/// Scenario: a server is started and dropped; the build's server, in its mode for one user, then sorts `a`, `Z`, `é` and `B` over the cluster, and gives the capital of `é`.
///
/// Expected behavior:
/// - it ends well, and answers `B`, `Z`, `a`, `é`, and `É`: the order of `C.UTF-8`, where a language's own puts `a` first, and a capital that the plain `C` does not know;
/// - it does not say that the cluster was not shut down properly.
#[test]
fn text_sorts_by_c_utf_8_and_a_stop_leaves_nothing_to_recover() {
    let place = Place::new();
    drop(Server::start(place.folders()).unwrap());

    let output = answered(
        &place,
        "SELECT string_agg(word, ' ' ORDER BY word) || ' ' || upper('é') AS said FROM unnest(ARRAY['a', 'Z', 'é', 'B']) AS word",
    );

    let [out, err] = [&output.stdout, &output.stderr].map(|said| String::from_utf8_lossy(said));
    assert!(output.status.success(), "{out}{err}");
    assert!(out.contains("said = \"B Z a é É\""), "{out}{err}");
    assert!(!err.contains("not properly shut down"), "{err}");
}

/// Each of the two database roles that the program makes logs in to its own Postgres over the socket with no password, as itself, and may serve there; so does each that an earlier release left there and that might not log in.
///
/// Scenario: a server is started and dropped; the build's server, in its mode for one user, makes the two roles as such a release made them, which may not log in; a server is started again, and the two are made there for the program; the database at its address is opened as each.
///
/// Expected behavior:
/// - each opens, as the role that it names, and nothing keeps it from serving.
#[tokio::test]
async fn each_of_the_two_roles_logs_in_over_the_socket() {
    let place = Place::new();
    drop(Server::start(place.folders()).unwrap());
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    for role in [callers, platform] {
        let made = answered(&place, &format!("CREATE ROLE {role} NOLOGIN"));
        let said = String::from_utf8_lossy(&made.stderr);
        assert!(made.status.success() && !said.contains("ERROR"), "{said}");
    }

    let server = Server::start(place.folders()).unwrap();
    let database = opened(server.address()).await;
    pg::made_roles(&database, TestDatabase::ROLES, TestDatabase::TIMEOUTS)
        .await
        .unwrap();

    let address = Address::read(server.address()).unwrap();
    for role in [callers, platform] {
        let own = address.with_user(role).unwrap();
        let own = Database::open(&own).await.unwrap();
        assert_eq!(own.role(), role);
        assert_eq!(pg::unready(&own).await, Ok(vec![]), "{role}");
    }
}

/// A server keeps the standard input that it was given open for its whole life, and the lock on that file with it.
///
/// Scenario: a server is started, on whose lock its caller keeps no hold; a database is opened and brought to the program's tables; the server is dropped.
///
/// Expected behavior:
/// - the lock is held once the server is ready, and still once it has served a connection;
/// - it is free once the server has ended.
#[tokio::test]
async fn a_server_holds_its_lock_for_its_whole_life() {
    let place = Place::new();
    let server = Server::start(place.folders()).unwrap();
    let ready = place.is_served();
    let database = opened(server.address()).await;
    shaped(&database).await;
    drop(database);

    let after_use = place.is_served();
    drop(server);

    assert_eq!([ready, after_use, place.is_served()], [true, true, false]);
}

/// A start hears that its server is ready, and opens no port, whatever a person wrote in the cluster's own file of settings.
///
/// Scenario: a server is started and dropped; the cluster's `postgresql.conf` then asks for a log in a file of its own and in the system's, of nothing below a panic, for a port on the loopback address and for a socket that everybody may open; a server is started again.
///
/// Expected behavior:
/// - the start is made, and its database opens;
/// - the cluster holds no folder of logs, the server listens on no address, and its socket is open to this user alone.
#[tokio::test]
async fn a_start_outranks_the_clusters_own_settings() {
    let place = Place::new();
    drop(Server::start(place.folders()).unwrap());
    let settings = place.cluster().join("postgresql.conf");
    let mut settings = File::options().append(true).open(settings).unwrap();
    settings
        .write_all(
            b"\nlogging_collector = on\nlog_destination = 'syslog'\nlog_min_messages = panic\nlisten_addresses = 'localhost'\nunix_socket_permissions = 0777\n",
        )
        .unwrap();
    drop(settings);

    let server = Server::start(place.folders()).unwrap();

    opened(server.address()).await;
    assert!(!place.cluster().join("log").exists());
    let named = place.named();
    assert_eq!(named[5], "", "{named:?}");
    assert_eq!(socket_mode(&place), 0o700);
}
