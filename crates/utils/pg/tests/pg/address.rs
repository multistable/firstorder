// SPDX-License-Identifier: Apache-2.0
//! A database's address, read once from its text.

use std::net::Ipv6Addr;
use std::time::Duration;

use firstorder_pg::{Address, Asker, Database, Failure, Timeouts, Unread};
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};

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

/// A text whose user and password slipped out of their place is not read, so that no line writes them as a host, a socket's folder or a database's name.
///
/// Scenario: addresses of a user `keeper` and a password `s3cret` are read with no `//` after the scheme, with one `/`, with `///`, and with a `/` in place of the `:` between the user and the password; then addresses whose database's name holds `:` or `/` alone; then the user and the password percent-encoded with their `@` in the host's place, given by the parameter `host`, and in a socket's folder, encoded and as the parameter `host`. The percent-encoded ones hold the placeholder `xxxx` as their password, which the scan for secrets passes over.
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
        "postgresql://keeper%3Axxxx%40127.0.0.1:5433/served",
        "postgresql:///served?host=keeper%3Axxxx%40127.0.0.1",
        "postgresql://%2Fkeeper%3Axxxx%40run/served",
        "postgresql:///served?host=/keeper:s3cret@run",
    ];

    let read = texts.map(|text| Address::read(text).err());

    assert_eq!(read, [Some(Unread::NotAnAddress); 10]);
}

/// A database's name is one of plain characters, as the driver reads it, so that a user and a password encoded twice in its place are not written encoded once.
///
/// Scenario: addresses whose database's name holds a user's part encoded twice, in the path and as the parameter `dbname`, a `%` encoded once, and a space, are read; then one whose name is of letters, digits, `.`, `-` and `_`. The encoded ones hold the placeholder `xxxx` as their password, which the scan for secrets passes over.
///
/// Expected behavior:
/// - the first four are `Unread::NotAnAddress`;
/// - the last is read, and written with its name as it is.
#[test]
fn a_database_name_of_more_than_plain_characters_is_not_read() {
    let texts = [
        "postgresql://db.example/served%253Axxxx%2540db.example",
        "postgresql://db.example/?dbname=served%253Axxxx%2540db.example",
        "postgresql://db.example/served%25",
        "postgresql://db.example/served%20again",
    ];

    let read = texts.map(|text| Address::read(text).err());
    let plain = Address::read("postgresql://db.example/served_2-test.db").unwrap();

    assert_eq!(read, [Some(Unread::NotAnAddress); 4]);
    assert_eq!(plain.to_string(), "db.example/served_2-test.db");
}

/// Whatever text it is given, the reader refuses it with one of its sentences, or writes a host or a socket's folder of plain characters alone, then a database's name of plain characters.
///
/// Scenario: texts of any characters are read; then texts of `postgresql://` and pieces of an address put together in any order: users, passwords, `@` and `:` as they are, percent-encoded and encoded twice, hosts, folders, the parameters `host`, `user` and `dbname`, `?`, `#`, `&`, `/`, `%` and `%` encoded.
///
/// Expected behavior:
/// - a text that is not read is refused with the sentence of a case of `Unread`, which holds nothing of it;
/// - an address that is read is written as letters, digits, `.`, `-`, `_` and `/`, or an IPv6 address in its brackets, then, after its last `/`, a name of letters, digits, `.`, `-` and `_`.
#[test]
fn whatever_text_is_read_what_is_written_of_it_is_plain() {
    let sentences = [
        Unread::NotAnAddress,
        Unread::Tls(Asker::Address),
        Unread::Tls(Asker::Environment),
    ]
    .map(|unread| unread.to_string());
    let piece = prop_oneof![
        Just("keeper"),
        Just("s3cret"),
        Just("2024"),
        Just(":"),
        Just("%3A"),
        Just("@"),
        Just("%40"),
        Just("%253A"),
        Just("%2540"),
        Just("%25"),
        Just("/"),
        Just("%2F"),
        Just("?"),
        Just("#"),
        Just("&"),
        Just("%"),
        Just("127.0.0.1"),
        Just("[::1]"),
        Just("db.example"),
        Just("served"),
        Just("host="),
        Just("user="),
        Just("dbname="),
        Just("sslmode=disable"),
    ];
    let built = proptest::collection::vec(piece, 0..12)
        .prop_map(|pieces| format!("postgresql://{}", pieces.concat()));
    let texts = prop_oneof![any::<String>(), built];
    let mut runner = TestRunner::new(Config {
        cases: 2000,
        ..Config::default()
    });

    let checked = runner.run(&texts, |text| {
        match Address::read(&text) {
            Err(unread) => prop_assert!(sentences.contains(&unread.to_string()), "{unread}"),
            Ok(address) => {
                let written = address.to_string();
                let (place, name) = written.rsplit_once('/').unwrap_or((written.as_str(), ""));
                let bracketed = place
                    .strip_prefix('[')
                    .and_then(|inner| inner.strip_suffix(']'))
                    .is_some_and(|inner| inner.parse::<Ipv6Addr>().is_ok());
                let plain = |character: char| {
                    character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
                };
                let folder = place
                    .chars()
                    .all(|character| character == '/' || plain(character));
                prop_assert!(bracketed || folder, "{text:?} is written {written:?}");
                prop_assert!(name.chars().all(plain), "{text:?} is written {written:?}");
            }
        }
        Ok(())
    });

    assert!(checked.is_ok(), "{checked:?}");
}

/// An IPv6 host is written in its brackets, whether its text gave them or not.
///
/// Scenario: an address that gives the host `::1` by its parameter `host`, with no brackets, and names the database `board`, is read and written; then one that gives `[::1]` in its URL and names the same database; then one that gives `::` by its parameter `host` and names no database.
///
/// Expected behavior:
/// - they are written `[::1]/board`, `[::1]/board` and `[::]`.
#[test]
fn an_ipv6_host_is_written_in_its_brackets_whether_its_text_gave_them_or_not() {
    let texts = [
        "postgresql://?host=::1&dbname=board",
        "postgresql://[::1]/board",
        "postgresql://?host=::",
    ];

    let written = texts.map(|text| Address::read(text).unwrap().to_string());

    assert_eq!(written, ["[::1]/board", "[::1]/board", "[::]"]);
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
/// - the first three are `Unread::Tls`, asked by the address, whose sentence says that the address asks by its `sslmode` and that this build speaks no TLS, and whose fix says to leave `sslmode` out of the address or to set it to `disable` or `prefer`;
/// - the last two are read.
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
            Some(Unread::Tls(Asker::Address)),
            Some(Unread::Tls(Asker::Address)),
            Some(Unread::Tls(Asker::Address)),
            None,
            None
        ]
    );
    let tls = Unread::Tls(Asker::Address);
    let said = tls.to_string();
    assert!(said.contains("by its `sslmode`"), "{said}");
    assert!(said.contains("speaks no TLS"), "{said}");
    assert_eq!(
        tls.fix(),
        Some(
            "Leave `sslmode` out of the database's address, or set it to `disable` or `prefer` there."
        )
    );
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
