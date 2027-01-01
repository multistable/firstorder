// SPDX-License-Identifier: Apache-2.0
//! `up` where no run of the built program can show it: roles that the server lacks, which every other test of the server may have made, or lets in by no password, an address that names no database, and a log that an earlier release kept without digests. What `up` leaves on a database is held by the built program's tests, what it does with a Postgres of its own by `machine`, and what it says of a role that may not serve by `roles`.

mod machine;
mod roles;

use std::path::Path;
use std::time::Duration;

use cli::Asked;
use landing_application::Landing;
use landing_infrastructure::GitHub;
use outward::TestServer;
use pg::{Address, DatabaseRoles, Failure, TestDatabase, Timeouts};
use serde_json::json;
use wire::Code;

use super::{Output, ROLES, Steps, TIMEOUTS, prepared};
use crate::handed::address;
use crate::refusals::{unlet, unmade, unopened};
use crate::refused::parts;
use crate::serve::SETTINGS;
use crate::tables::tests::undigested;

/// Two roles that could not be made are refused by why: where the role of the address may make none, as a wrong line that says which two are missing; and where the database was busy or went, as anywhere.
///
/// Scenario: the making of the two roles fails with Postgres's code for a right that is not held, `42501`; then as `Busy`; then as `Lost`; then with another code.
///
/// Expected behavior:
/// - the first is `usage`, whose details name the database and the two roles, and whose fix is to have the server's administrator make whichever is missing, with the three statements that make a role as `up` does and give it a password, with a placeholder for the role and for the password;
/// - the others are `busy`, `away` and `bug`.
#[test]
fn roles_that_could_not_be_made_are_refused_by_why() {
    let address = Address::read("postgresql://keeper@db.example/firstorder").unwrap();
    let reported = |code: &str| Failure::Reported {
        code: Some(code.to_owned()),
        words: "the server's own words".to_owned(),
    };

    let missing = unmade(reported("42501"), ROLES, &address, "up");
    let others = [Failure::Busy, Failure::Lost, reported("22023")]
        .map(|failure| unmade(failure, ROLES, &address, "up").refusal.code());

    let (code, _, fix, details) = parts(&missing);
    assert_eq!(code, Code::Usage);
    assert_eq!(
        fix,
        "Have the server's administrator make whichever of the two roles that the details name is missing, so that it logs in as the role that the address names does, with its password in the place of `<password>`, and with a limit to each of its two waits: `CREATE ROLE <role> LOGIN PASSWORD '<password>'`, `ALTER ROLE <role> SET lock_timeout = '5s'` and `ALTER ROLE <role> SET idle_in_transaction_session_timeout = '10s'`; then run `up` again."
    );
    assert_eq!(
        details,
        json!({
            "database": "db.example/firstorder",
            "roles": ["firstorder_front", "firstorder_engine"],
        })
    );
    assert_eq!(others, [Code::Busy, Code::Away, Code::Bug]);
}

/// The two roles are made before the tables, whose migrations grant to them: where they cannot be made, no migration has run.
///
/// Scenario: the migrations' database role of an empty test database, which may make no role, prepares it for two roles that the server does not hold, whose names open with the database's own.
///
/// Expected behavior:
/// - it is refused `usage`, whose details name the two roles, and not for a migration that found no such role;
/// - the database holds no table.
#[tokio::test]
async fn the_roles_are_made_before_the_tables() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    let address = Address::read("postgresql://keeper@db.example/firstorder").unwrap();
    let [callers, platform] = ["callers", "platform"].map(|key| format!("{}_{key}", test.name()));
    let roles = DatabaseRoles {
        callers: &callers,
        platform: &platform,
    };

    let answer = prepared(test.database(), roles, &address, "up").await;
    let tables = test.tables().await.unwrap();
    test.remove().await.unwrap();

    let refused = answer.err().unwrap();
    let (code, message, _, details) = parts(&refused);
    assert_eq!(code, Code::Usage, "{message}");
    assert_eq!(details["roles"], json!([callers, platform]));
    assert!(tables.is_empty(), "{tables:?}");
}

/// The two timeouts that `up` gives each role that it makes are its own numbers, so that a change to one is a change to a test too.
///
/// Scenario: they are read.
///
/// Expected behavior:
/// - a role waits 5 s for a lock and leaves a transaction idle 10 s, at most.
#[test]
fn the_roles_timeouts_are_ups_own_numbers() {
    let [lock, idle] = [5, 10].map(Duration::from_secs);

    assert_eq!(TIMEOUTS, Timeouts { lock, idle });
}

/// The two roles that the tests' server lets in by no password: each may log in, and has none.
const WORDLESS: DatabaseRoles<'static> = DatabaseRoles {
    callers: "firstorder_test_wordless_callers",
    platform: "firstorder_test_wordless_platform",
};

/// Returns `up`'s steps for the person `ada`, whose credentials file is `file`, with the two roles `roles`, and a forge that is not there.
fn steps<'a>(file: &'a Path, roles: DatabaseRoles<'a>) -> Steps<'a> {
    let (_, outward) = TestServer::start(Vec::new(), None).unwrap();
    Steps {
        asked: Asked {
            id: crate::database::local_id().ok().unwrap(),
            admin: "ada@localhost".parse().unwrap(),
        },
        file,
        landing: Landing::new(GitHub::new(outward, "http://127.0.0.1", None).unwrap()),
        settings: SETTINGS,
        roles,
        output: Output::Elsewhere,
    }
}

/// An address that names no database is refused before anything is opened there, since Postgres takes the user's name for the database's, and each of the two roles would reach another.
///
/// Scenario: `up`'s steps are taken by two addresses of a socket that is not there, one that names no database, and one that gives it the empty name.
///
/// Expected behavior:
/// - each is refused `usage`, and not `away`, as the opening of that database would be;
/// - its message says that the address names no database, and what the two roles would reach;
/// - its fix is to name the database in the address, and then to run `up` again;
/// - its details hold the address as it is written, with no database's name.
#[tokio::test]
async fn an_address_that_names_no_database_is_refused_before_it_is_opened() {
    for (given, written) in [
        ("", "/firstorder-no-such-folder"),
        ("&dbname=", "/firstorder-no-such-folder/"),
    ] {
        let text = format!("postgres://?host=/firstorder-no-such-folder&user=nobody{given}");
        let address = Address::read(&text).unwrap();
        let steps = steps(Path::new("/firstorder-no-such-folder/file"), ROLES);

        let ended = steps.done(&address).await;

        let (code, message, fix, details) = parts(&ended.err().unwrap());
        assert_eq!(code, Code::Usage, "{message}");
        assert_eq!(
            message,
            format!(
                "The database at `{written}` was not opened, since the program's two roles are to log in there. The address names no database, so Postgres takes the user's name for the database's, and the same address with another user would reach another database."
            )
        );
        assert_eq!(
            fix,
            "Name the database in the database's address, after its host, as `postgresql://<user>@<host>:<port>/<database>` does. Then run `up` again."
        );
        assert_eq!(details, json!({ "database": written }));
    }
}

/// A named database whose server does not let the two roles log in as the address's own login does is refused before anything is served, with the role, the server's own reason, and what a person runs there.
///
/// Scenario: on the tests' server, which asks for a password, the tests' superuser makes the two roles as `up` makes them, with none; `up`'s steps are then taken for them by the address of the migrations' database role.
///
/// Expected behavior:
/// - it is refused `usage`, whose details give the database, the first of the two roles and Postgres's code for a password that fails, `28P01`;
/// - its fix holds the two statements that give each role a password, with a placeholder in its place, and then says to run `up` again;
/// - neither the message nor the fix holds the address's password;
/// - no organisation is made, and no credentials file.
#[tokio::test]
async fn a_database_whose_two_roles_cannot_log_in_is_refused_with_its_fix() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    pg::made_roles(test.superuser(), WORDLESS, TIMEOUTS)
        .await
        .unwrap();
    let given = address(&test);
    let shared = given
        .split_once("://")
        .and_then(|(_, rest)| rest.split_once('@')?.0.split_once(':'))
        .map(|(_, shared)| shared.to_owned());
    let file = std::env::temp_dir().join(format!("firstorder-up-{}.toml", test.name()));
    let steps = steps(&file, WORDLESS);

    let ended = steps.done(&Address::read(&given).unwrap()).await;
    let none = test
        .kept(
            "DO $$ BEGIN
                IF EXISTS (SELECT FROM organisations) THEN
                    RAISE EXCEPTION 'an organisation was made';
                END IF;
            END $$",
        )
        .await;
    let name = test.name().to_owned();
    test.remove().await.unwrap();

    let (code, message, fix, details) = parts(&ended.err().unwrap());
    assert_eq!(code, Code::Usage, "{message}");
    assert_eq!(details["role"], WORDLESS.callers);
    assert_eq!(details["postgres_code"], "28P01", "{message}");
    let database = details["database"].as_str().unwrap();
    assert!(database.ends_with(&format!("/{name}")), "{database}");
    for role in [WORDLESS.callers, WORDLESS.platform] {
        let statement = format!("`ALTER ROLE {role} LOGIN PASSWORD '<password>'`");
        assert!(fix.contains(&statement), "{fix}");
    }
    assert!(fix.ends_with("; then run `up` again."), "{fix}");
    let shared = shared.expect("the tests' server asks for a password");
    assert!(!format!("{message}{fix}").contains(&format!("'{shared}'")));
    assert_eq!(none, Ok(()));
    assert!(!file.exists());
}

/// A part's database that does not open for another reason than its login is refused as any database is.
///
/// Scenario: the opening of a part's database fails as `Lost`, with Postgres's code for a database that is not there, `3D000`, and with a failure of the driver's own.
///
/// Expected behavior:
/// - each is refused as the opening of a database that `up` was named is, word for word.
#[test]
fn a_part_that_fails_to_open_otherwise_is_refused_as_any_database_is() {
    let address = Address::read("postgresql://keeper@db.example/firstorder").unwrap();
    let reported = |code: Option<&str>| Failure::Reported {
        code: code.map(str::to_owned),
        words: "the server's own words".to_owned(),
    };

    for failure in [Failure::Lost, reported(Some("3D000")), reported(None)] {
        let part = unlet(&failure, &address, ROLES.callers, ROLES, "up");

        assert_eq!(parts(&part), parts(&unopened(&failure, &address, "up")));
    }
}

/// A database whose log holds a line kept without a digest is refused by `up` as by `migrate`, before any context's migrations run on it, and is left as it was.
///
/// Scenario: a database whose log an earlier release kept without digests is prepared for `up`, for the tests' two roles; the names of its tables and its history are listed before and after.
///
/// Expected behavior:
/// - it is refused `usage`, whose message says that the log holds lines kept without a digest, and why they are given none, and whose fix says to begin the log again on a new, empty database;
/// - the database holds the tables that it held, and its history the migrations that it held.
#[tokio::test]
async fn up_refuses_a_log_kept_without_digests_and_makes_nothing() {
    let empty = undigested().await;
    let before = (
        empty.tables().await.unwrap(),
        empty.versions().await.unwrap(),
    );
    let at = Address::read(&address(&empty)).unwrap();

    let database = empty.database();
    let answer = prepared(database, TestDatabase::ROLES, &at, "up").await;
    let after = (
        empty.tables().await.unwrap(),
        empty.versions().await.unwrap(),
    );
    empty.remove().await.unwrap();

    let (code, message, fix, _) = parts(&answer.err().unwrap());
    assert_eq!(code, Code::Usage, "{message} {fix}");
    assert!(
        message.ends_with("Its log holds lines that were kept without a digest, and a digest given to them now would vouch for nothing."),
        "{message}"
    );
    assert!(fix.starts_with("Name a new, empty database, "), "{fix}");
    assert!(fix.contains("begin the log again there"), "{fix}");
    assert_eq!(after, before);
}
