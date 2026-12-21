// SPDX-License-Identifier: Apache-2.0
//! A database's address, read once from its text.

use std::time::Duration;

use firstorder_pg::{Address, Database, Failure, Timeouts, Unread};

/// An address is written as its host and its database's name alone, whatever else its text holds.
///
/// Scenario: an address whose text holds a user, a password, a port and a parameter is read, and written by `Display` and by `Debug`.
///
/// Expected behavior:
/// - it is written `db.example/firstorder`, and as `Address(db.example/firstorder)` for debugging;
/// - neither holds the user, the password or the port.
#[test]
fn an_address_is_written_as_its_host_and_its_database_alone() {
    let address =
        Address::read("postgresql://keeper:s3cret@db.example:5433/firstorder?sslmode=disable")
            .unwrap();
    let written = [address.to_string(), format!("{address:?}")];

    assert_eq!(
        written,
        [
            "db.example/firstorder".to_owned(),
            "Address(db.example/firstorder)".to_owned()
        ]
    );
    for text in &written {
        for secret in ["keeper", "s3cret", "5433"] {
            assert!(!text.contains(secret), "{text}");
        }
    }
}

/// An address that is reached through a socket is written as the socket's folder and the database's name.
///
/// Scenario: an address whose parameter `host` names a folder, and whose parameter `user` names its user, is read and written.
///
/// Expected behavior:
/// - it is written `/var/run/postgresql/firstorder`.
#[test]
fn an_address_through_a_socket_is_written_as_its_folder_and_its_database() {
    let address =
        Address::read("postgres:///firstorder?host=/var/run/postgresql&user=keeper").unwrap();

    assert_eq!(address.to_string(), "/var/run/postgresql/firstorder");
}

/// A text that is no Postgres address is not read, and what refuses it keeps nothing of it.
///
/// Scenario: words, a URL of another scheme and the empty text are read as addresses.
///
/// Expected behavior:
/// - each is `Unread::NotAnAddress`, whose sentence says what an address is and holds none of the three.
#[test]
fn a_text_that_is_no_postgres_address_is_not_read() {
    let texts = [
        "not an address",
        "https://keeper:s3cret@db.example/firstorder",
        "",
    ];

    let read = texts.map(|text| Address::read(text).err());

    assert_eq!(read, [Some(Unread::NotAnAddress); 3]);
    let said = Unread::NotAnAddress.to_string();
    assert!(
        said.starts_with("The text is no Postgres address"),
        "{said}"
    );
    assert!(!said.contains("s3cret"), "{said}");
}

/// A text whose user and password slipped out of their place is not read, so that no line writes them as a host or a database's name.
///
/// Scenario: addresses of a user `keeper` and a password `s3cret` are read with no `//` after the scheme, with one `/`, with `///`, and with a `/` in place of the `:` between the user and the password; then addresses whose database's name holds `:` or `/` alone.
///
/// Expected behavior:
/// - each is `Unread::NotAnAddress`.
#[test]
fn a_text_whose_user_and_password_slipped_out_of_place_is_not_read() {
    let texts = [
        "postgresql:keeper:s3cret@127.0.0.1:5433/served",
        "postgresql:/keeper:s3cret@127.0.0.1:5433/served",
        "postgresql:///keeper:s3cret@127.0.0.1:5433/served",
        "postgresql://keeper/s3cret@db.example/served",
        "postgresql://db.example/served:again",
        "postgresql://db.example/served/again",
    ];

    let read = texts.map(|text| Address::read(text).err());

    assert_eq!(read, [Some(Unread::NotAnAddress); 6]);
}

/// An address that names no database is written as its host alone, never with the user's name that Postgres takes in its place.
///
/// Scenario: an address of a user `keeper` on a host and a port, naming no database, is read and written; then one through a socket's folder, naming its user by the parameter `user`.
///
/// Expected behavior:
/// - they are written `127.0.0.1` and `/var/run/postgresql`, neither with `keeper`.
#[test]
fn an_address_that_names_no_database_is_written_as_its_host_alone() {
    let texts = [
        "postgresql://keeper@127.0.0.1:5433",
        "postgres://?host=/var/run/postgresql&user=keeper",
    ];

    let written = texts.map(|text| Address::read(text).unwrap().to_string());

    assert_eq!(
        written,
        ["127.0.0.1".to_owned(), "/var/run/postgresql".to_owned()]
    );
}

/// An address that asks for TLS is not read, since this build speaks none to its database, and one that does not ask for it is.
///
/// Scenario: addresses are read whose `sslmode` is `require`, `verify-ca` and `verify-full`, then `prefer` and `disable`.
///
/// Expected behavior:
/// - the first three are `Unread::Tls`, whose sentence says that this build speaks no TLS, and the last two are read.
#[test]
fn an_address_that_asks_for_tls_is_not_read() {
    let read = ["require", "verify-ca", "verify-full", "prefer", "disable"].map(|mode| {
        Address::read(&format!(
            "postgresql://keeper@db.example/firstorder?sslmode={mode}"
        ))
        .err()
    });

    assert_eq!(
        read,
        [
            Some(Unread::Tls),
            Some(Unread::Tls),
            Some(Unread::Tls),
            None,
            None
        ]
    );
    assert!(Unread::Tls.to_string().contains("speaks no TLS"));
}

/// An address holds a password where the driver reads one: in its user's part, or as its parameter `password`, whose name is read decoded.
///
/// Scenario: addresses are read whose user's part holds a password; whose parameter `password` holds one; whose parameter's name is written `pass%77ord`; and that hold none. The placeholder `xxxx` is one that the scan for secrets passes over.
///
/// Expected behavior:
/// - the first three hold a password, and the last does not.
#[test]
fn an_address_holds_a_password_where_the_driver_reads_one() {
    let texts = [
        "postgresql://keeper:s3cret@db.example/firstorder",
        "postgresql://keeper@db.example/firstorder?password=xxxx",
        "postgresql://keeper@db.example/firstorder?pass%77ord=xxxx",
        "postgresql://keeper@db.example/firstorder?sslmode=disable",
    ];

    let held = texts.map(|text| Address::read(text).unwrap().holds_password());

    assert_eq!(held, [true, true, true, false]);
}

/// A database whose socket is not found is lost at once, and not waited for.
///
/// Scenario: a database is opened at an address whose socket's folder does not exist.
///
/// Expected behavior:
/// - opening it fails as `Failure::Lost`.
#[tokio::test]
async fn a_database_whose_socket_is_not_found_is_lost() {
    let address =
        Address::read("postgres:///firstorder?host=/firstorder-no-such-folder&user=keeper")
            .unwrap();
    let timeouts = Timeouts {
        lock: Duration::from_secs(1),
        idle: Duration::from_secs(1),
    };

    let opened = Database::open(&address, timeouts).await.err();

    assert_eq!(opened, Some(Failure::Lost));
}
