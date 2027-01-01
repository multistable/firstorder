// SPDX-License-Identifier: Apache-2.0
//! `serve`'s database, as the built program reads its address and opens it: an address out of place, or asking for TLS that would not prove which server answers, refused as it is read; a password that the address leaves to a file; a database that cannot be reached, that its server refuses, or whose server asks for a way to sign in that the driver lacks. A login by a token is in `login`.

mod login;

use std::ffi::OsStr;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::thread;

use serde_json::json;

use crate::running::{WAIT, ended};
use crate::schema::admitted;
use crate::serve::{LOOPBACK, SCHEMA, VARIABLE, fresh, front};
use crate::unreached::NOWHERE;

/// A database that cannot be reached is refused `away`, named by its socket's folder and its name alone; an address given as an argument stands over the variable.
///
/// Scenario: the program serves on an address given as `--database` whose socket's folder does not exist, with `FIRSTORDER_DATABASE` set to bytes that are no text.
///
/// Expected behavior:
/// - it exits 7 with one line, which the committed schema admits: the refusal `away`, to be tried again;
/// - its message names the database as `/firstorder-no-such-folder/firstorder`, and so do its details, under `database`; the line holds no user;
/// - it offers `serve` again first, as it ran, with its key's file, that of the secret of the forge's app and the database as placeholders, `<signing_key>`, `<delivery_secret>` and `<database>`, that it says.
#[test]
fn a_database_that_cannot_be_reached_is_away() {
    let mut command = front(&["--listen", LOOPBACK]);
    command
        .args(["--database", NOWHERE])
        .env(VARIABLE, OsStr::from_bytes(&[0xff]));

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(7), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(
        (&answer["error"]["code"], &answer["error"]["retryable"]),
        (&json!("away"), &json!(true))
    );
    assert_eq!(
        answer["error"]["message"],
        json!("The database at `/firstorder-no-such-folder/firstorder` cannot be reached.")
    );
    assert_eq!(
        answer["error"]["details"],
        json!({ "database": "/firstorder-no-such-folder/firstorder" })
    );
    let again = &answer["next_actions"][0];
    assert_eq!(
        again["command"],
        format!(
            "firstorder serve --part front --listen {LOOPBACK} --signing-key <signing_key> --delivery-secret <delivery_secret> --database <database>"
        )
    );
    for withheld in ["signing_key", "delivery_secret", "database"] {
        assert!(
            again["params"][withheld]["description"].is_string(),
            "{again}"
        );
    }
    assert!(!answer.to_string().contains("nobody"), "{answer}");
}

/// An address whose user and password slipped out of place is refused `usage` before anything connects, given as an argument or held by the variable, and no line holds the password or the user, whether they slipped into the database's name, the host or a socket's folder, or came from `PGHOST`; nor does one whose parameter `password` is named in percent-encoding.
///
/// Scenario: the program serves on each of seven addresses of a user `keeper` and a password `s3cret`: four whose `//` or `:` slipped, one with them percent-encoded with their `@` in the host's place, one with them in the parameter `host`, and one with them in a socket's folder; each given as `--database`, then held by `FIRSTORDER_DATABASE` (the percent-encoded ones hold the placeholder `xxxx` as their password, which the scan for secrets passes over); then on an address that names no host, where `PGHOST` holds them; then on an address given as `--database` whose parameter is named `pass%77ord`, with the placeholder `xxxx` that the scan for secrets passes over.
///
/// Expected behavior:
/// - each exits 2 with one line, which the committed schema admits: the refusal `usage`;
/// - each but the last says that the address does not read, and the last that it holds a password;
/// - no line holds `s3cret`, `xxxx` or `keeper`.
#[test]
fn an_address_out_of_place_is_refused_and_no_line_holds_its_password() {
    let slipped = [
        "postgresql:keeper:s3cret@127.0.0.1:5433/served",
        "postgresql:/keeper:s3cret@127.0.0.1:5433/served",
        "postgresql:///keeper:s3cret@127.0.0.1:5433/served",
        "postgresql://keeper/s3cret@db.example/served",
        "postgresql://keeper%3Axxxx%40127.0.0.1:5433/served",
        "postgresql:///served?host=keeper%3Axxxx%40127.0.0.1",
        "postgresql:///served?host=/keeper:s3cret@run",
    ];
    let mut runs = Vec::new();
    for address in slipped {
        let mut given = front(&["--listen", LOOPBACK]);
        given.args(["--database", address]);
        let mut held = front(&["--listen", LOOPBACK]);
        held.env(VARIABLE, address);
        runs.push((ended(&mut given), "does not read"));
        runs.push((ended(&mut held), "does not read"));
    }
    let mut hosted = front(&["--listen", LOOPBACK]);
    hosted
        .env(VARIABLE, "postgresql:///served")
        .env("PGHOST", "keeper:s3cret@127.0.0.1");
    runs.push((ended(&mut hosted), "does not read"));
    let mut encoded = front(&["--listen", LOOPBACK]);
    encoded.args([
        "--database",
        "postgresql://keeper@db.example/served?pass%77ord=xxxx",
    ]);
    runs.push((ended(&mut encoded), "holds a password"));

    for ((exit, answer), said) in runs {
        assert_eq!(exit, Some(2), "{answer}");
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!(answer["error"]["code"], json!("usage"));
        let message = answer["error"]["message"].as_str().unwrap();
        assert!(message.contains(said), "{message}");
        for secret in ["s3cret", "xxxx", "keeper"] {
            assert!(!answer.to_string().contains(secret), "{answer}");
        }
    }
}

/// TLS that would not prove which server answers, asked for by an address, or by the environment's `PGSSLMODE` for an address that names no `sslmode`, is refused `usage` as the address is read, before anything connects; the refusal says which asked and what is missing, and its fix says how that one stops asking.
///
/// Scenario: the program serves on an address given as `--database` whose `sslmode` is `require`, then held by `FIRSTORDER_DATABASE` with `sslmode` of `verify-full` and no authority's certificate; then on an address held by the variable that names no `sslmode`, with `PGSSLMODE` set to `require`, and to `verify-full`; then on that address with `PGSSLMODE` set to `prefer`, where no database answers.
///
/// Expected behavior:
/// - the first four exit 2 with one line, which the committed schema admits: the refusal `usage`;
/// - the first says that the address asks, by its `sslmode`, in a mode that does not check the server, and the second that it names no authority's certificate; the fix of each names `sslrootcert`, and says to leave `sslmode` out for no TLS;
/// - the third says that the environment asks, by `PGSSLMODE`, in a mode that does not check the server, and the fourth that the address names no authority's certificate; the fix of each names `sslrootcert`, and says to unset the variable for no TLS;
/// - the last is not refused for TLS: it reads, and is `away`.
#[test]
fn an_address_whose_tls_proves_no_server_is_refused_as_it_is_read() {
    let mut given = front(&["--listen", LOOPBACK]);
    given.args([
        "--database",
        "postgresql://keeper@127.0.0.1:5433/served?sslmode=require",
    ]);
    let mut held = front(&["--listen", LOOPBACK]);
    held.env(
        VARIABLE,
        "postgresql://keeper@127.0.0.1:5433/served?sslmode=verify-full",
    );

    let mut asked = front(&["--listen", LOOPBACK]);
    asked.env(VARIABLE, NOWHERE).env("PGSSLMODE", "require");
    let mut missing = front(&["--listen", LOOPBACK]);
    missing
        .env(VARIABLE, NOWHERE)
        .env("PGSSLMODE", "verify-full");
    let mut fixed = front(&["--listen", LOOPBACK]);
    fixed.env(VARIABLE, NOWHERE).env("PGSSLMODE", "prefer");

    let runs = [
        (
            ended(&mut given),
            "does not check that the server is the one",
            "by its `sslmode`",
            "or leave `sslmode` out",
        ),
        (
            ended(&mut held),
            "names no authority's certificate",
            "by its `sslmode`",
            "or leave `sslmode` out",
        ),
        (
            ended(&mut asked),
            "does not check that the server is the one",
            "by `PGSSLMODE`",
            "or unset `PGSSLMODE`",
        ),
        (
            ended(&mut missing),
            "names no authority's certificate",
            "by `PGSSLMODE`",
            "or unset `PGSSLMODE`",
        ),
    ];
    let (exit, answer) = ended(&mut fixed);

    for ((exit, answer), missing, asker, fix) in runs {
        assert_eq!(exit, Some(2), "{answer}");
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!(answer["error"]["code"], json!("usage"));
        let message = answer["error"]["message"].as_str().unwrap();
        assert!(message.contains(missing), "{message}");
        assert!(message.contains(asker), "{message}");
        let said = answer["fix"].as_str().unwrap();
        assert!(said.contains(fix), "{said}");
        assert!(said.contains("`sslrootcert`"), "{said}");
    }
    assert_eq!(exit, Some(7), "{answer}");
    assert_eq!(answer["error"]["code"], json!("away"), "{answer}");
}

/// A database that its server refuses to open is refused `usage`, since the address is what is wrong, and named by its host and its name alone.
///
/// Scenario: a test database is made and its address handed to the program, then the test database is removed before the program serves it.
///
/// Expected behavior:
/// - it exits 2 with one line, the refusal `usage`, whose message says that the database refused the connection;
/// - its details give Postgres's code for a database that does not exist, `3D000`, under `postgres_code`, and the database by its host and its name, under `database`.
#[tokio::test]
async fn a_database_that_its_server_refuses_is_usage() {
    let test = fresh().await;
    let mut command = front(&["--listen", LOOPBACK]);
    test.hand_to(&mut command, VARIABLE);
    let name = test.name().to_owned();
    test.remove().await.unwrap();

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(2), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(message.contains("refused the connection"), "{message}");
    let details = &answer["error"]["details"];
    assert_eq!(details["postgres_code"], json!("3D000"), "{answer}");
    let database = details["database"].as_str().unwrap();
    assert!(database.ends_with(&format!("/{name}")), "{answer}");
}

/// Reads one message of Postgres's protocol from `stream`, its length first, and returns its body.
fn message(stream: &mut TcpStream) -> std::io::Result<Vec<u8>> {
    let mut length = [0; 4];
    stream.read_exact(&mut length)?;
    let mut body = vec![0; usize::try_from(u32::from_be_bytes(length)).unwrap_or(4) - 4];
    stream.read_exact(&mut body)?;
    Ok(body)
}

/// Stands in for a Postgres server that asks for a password in clear: takes one connection of `database`, asks once it has read the message that opens it, and returns the password that comes, without the byte that ends it.
fn asks_in_clear(database: &TcpListener) -> std::io::Result<String> {
    let (mut stream, _) = database.accept()?;
    stream.set_read_timeout(Some(WAIT))?;
    message(&mut stream)?;
    stream.write_all(&[b'R', 0, 0, 0, 8, 0, 0, 0, 3])?;
    let mut kind = [0];
    stream.read_exact(&mut kind)?;
    let said = message(&mut stream)?;
    Ok(String::from_utf8_lossy(&said)
        .trim_end_matches('\0')
        .to_owned())
}

/// The password of an address that holds none comes from the file that `PGPASSFILE` names, a `.pgpass` file, by the line of its host, its port, its database and its user, as the refusal of an address that holds one says to give it.
///
/// Scenario: a test's socket on the loopback stands in for a Postgres server that asks for a password in clear, and goes once it has it; a file that its owner alone may read holds two lines for that host and port, of another user and then of the address's; the program serves on a database at that socket, with `PGPASSFILE` naming the file and no `PGPASSWORD`.
///
/// Expected behavior:
/// - the server is sent the password of the second line;
/// - the program exits 7, since the server went, and its line holds neither password.
#[test]
fn a_password_that_the_address_leaves_out_comes_from_a_pgpass_file() {
    let database = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = database.local_addr().unwrap().port();
    let server = thread::spawn(move || asks_in_clear(&database));
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("firstorder-pgpass");
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join("pgpass");
    let lines = format!(
        "127.0.0.1:{port}:served:another:not-this-one\n127.0.0.1:{port}:served:keeper:from-the-file\n"
    );
    fs::write(&file, lines).unwrap();
    // On Linux the driver passes by a file that others than its owner may read.
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    let mut command = front(&["--listen", LOOPBACK]);
    command
        .env(
            VARIABLE,
            format!("postgresql://keeper@127.0.0.1:{port}/served"),
        )
        .env("PGPASSFILE", &file)
        .env_remove("PGPASSWORD");

    let (exit, answer) = ended(&mut command);
    let sent = server.join().unwrap().unwrap();

    assert_eq!(sent, "from-the-file");
    assert_eq!(exit, Some(7), "{answer}");
    for password in ["not-this-one", "from-the-file"] {
        assert!(!answer.to_string().contains(password), "{answer}");
    }
}

/// Stands in for a Postgres server that asks for GSSAPI: takes one connection of `database`, answers a request for TLS, whose body is its code, 80877103, with `N`, answers the first message after it with the request for GSSAPI, and holds the connection until the client closes it or [`WAIT`] passes.
fn asks_for_gssapi(database: &TcpListener) -> std::io::Result<()> {
    let (mut stream, _) = database.accept()?;
    stream.set_read_timeout(Some(WAIT))?;
    if message(&mut stream)? == 80_877_103_u32.to_be_bytes() {
        stream.write_all(b"N")?;
        message(&mut stream)?;
    }
    stream.write_all(&[b'R', 0, 0, 0, 8, 0, 0, 0, 7])?;
    stream.read_to_end(&mut Vec::new())?;
    Ok(())
}

/// A server that asks for a way to sign in that the driver lacks is refused `usage`, which says only what is known: the driver failed, and Postgres gave no code.
///
/// Scenario: a test's socket on the loopback stands in for a Postgres server that asks for GSSAPI: it answers a request for TLS with `N`, and the program's first message with the request for GSSAPI; the program serves on a database at that socket.
///
/// Expected behavior:
/// - it exits 2 with one line, which the committed schema admits: the refusal `usage`, whose message says that the driver failed and Postgres gave no code, and not that Postgres had not answered;
/// - its fix says first to see that the database asks for a password, and then to report the refusal;
/// - its details give the database by its host and its name.
#[test]
fn a_server_that_asks_for_a_way_to_sign_in_that_the_driver_lacks_is_usage() {
    let database = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = database.local_addr().unwrap().port();
    thread::spawn(move || asks_for_gssapi(&database));
    let mut command = front(&["--listen", LOOPBACK]);
    command.env(
        VARIABLE,
        format!("postgresql://keeper@127.0.0.1:{port}/served"),
    );

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(2), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(answer["error"]["code"], json!("usage"), "{answer}");
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.ends_with("The driver failed, and Postgres gave no code."),
        "{message}"
    );
    let fix = answer["fix"].as_str().unwrap();
    assert!(
        fix.starts_with("See that the database asks its clients for a password"),
        "{fix}"
    );
    assert!(fix.contains("If it does, report the refusal"), "{fix}");
    assert_eq!(
        answer["error"]["details"]["database"],
        json!("127.0.0.1/served"),
        "{answer}"
    );
}
