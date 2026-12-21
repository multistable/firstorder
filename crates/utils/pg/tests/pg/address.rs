// SPDX-License-Identifier: Apache-2.0
//! A database's address, read once from its text.

use std::time::Duration;

use firstorder_pg::{Address, Database, Failure, NotAnAddress, Timeouts};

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
/// - each is `NotAnAddress`, whose sentence says what an address is and holds none of the three.
#[test]
fn a_text_that_is_no_postgres_address_is_not_read() {
    let texts = [
        "not an address",
        "https://keeper:s3cret@db.example/firstorder",
        "",
    ];

    let read = texts.map(|text| Address::read(text).err());

    assert_eq!(read, [Some(NotAnAddress); 3]);
    let said = NotAnAddress.to_string();
    assert!(
        said.starts_with("The text is no Postgres address"),
        "{said}"
    );
    assert!(!said.contains("s3cret"), "{said}");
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
