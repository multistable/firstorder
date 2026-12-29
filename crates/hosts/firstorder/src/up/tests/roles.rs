// SPDX-License-Identifier: Apache-2.0
//! What `up` says, by its own steps, of a role that a part logs in as and that may not serve, or may not connect to the database, each reason planted on a database of the tests' server: `up` names the two roles itself, so a person mends the role, and no address.

use pg::{Address, DatabaseRoles, TestDatabase};
use serde_json::{Value, json};
use wire::Code;

use super::steps;
use crate::handed::address;
use crate::refused::parts;

/// Makes a test database that the front's role `front`, which the server does not hold yet, and the tests' two roles reach.
async fn made(front: &str) -> TestDatabase {
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    TestDatabase::create_with(TestDatabase::TIMEOUTS, &[front, callers, platform])
        .await
        .unwrap()
}

/// Returns the name of a front's role that no other test makes.
fn planted() -> String {
    format!("firstorder_planted_{:016x}", getrandom::u64().unwrap())
}

/// Takes `up`'s steps on `test`, by the address of the migrations' database role, with `front` as the front's role, and returns the refusal that they end with, held to be the front's, with its reasons and its fix.
async fn refused(test: &TestDatabase, front: &str) -> (Value, String) {
    let given = Address::read(&address(test)).unwrap();
    let file = std::env::temp_dir().join("firstorder-no-such-folder/file");
    let roles = DatabaseRoles {
        callers: front,
        platform: TestDatabase::ROLES.platform,
    };

    let ended = steps(&file, roles).done(&given).await;

    let (code, message, fix, details) = parts(&ended.err().unwrap());
    assert_eq!(code, Code::Usage, "{message}");
    assert_eq!(details["part"], "front", "{message}");
    assert_eq!(details["role"], front, "{message}");
    (details["reasons"].clone(), fix)
}

/// A role that `up` finds on the server, and that may not serve, is refused with what is to be taken from the role, and a person who does it is not refused for that again.
///
/// Scenario: the server holds a front's role of the test's own, which the tests' superuser makes a superuser that may also pass every row rule by; `up`'s steps are taken; the superuser then does what the fix said, makes the role a member of the migrations' database role, which owns the tables, and turns its wait for a lock off in the database; and `up`'s steps are taken again.
///
/// Expected behavior:
/// - the first run is refused for the two rights alone, and its fix takes each from the role;
/// - the second is refused for the membership and the wait alone, so that what the first fix said had ended the first two; its fix ends the membership, and names the three places of the limit;
/// - each fix ends by saying to run `up` again, and neither names a user of the address.
#[tokio::test]
async fn a_role_that_may_not_serve_is_refused_by_up_with_what_ends_that() {
    let front = planted();
    let test = made(&front).await;
    let owner = test.database().role();
    let name = test.name().to_owned();

    test.administered(format!("ALTER ROLE {front} SUPERUSER BYPASSRLS"))
        .await
        .unwrap();
    let rights = refused(&test, &front).await;
    test.administered(format!(
        "ALTER ROLE {front} NOSUPERUSER;
        ALTER ROLE {front} NOBYPASSRLS;
        GRANT {owner} TO {front};
        ALTER ROLE {front} IN DATABASE {name} SET lock_timeout = 0"
    ))
    .await
    .unwrap();
    let member = refused(&test, &front).await;
    test.administered(format!("DROP OWNED BY {front}; DROP ROLE {front}"))
        .await
        .unwrap();
    test.remove().await.unwrap();

    let whys = json!([
        format!("`{front}` is a superuser, whom no row rule binds"),
        format!("`{front}` may pass every row rule by"),
    ]);
    let fix = format!(
        "Have the server's administrator make `{front}` no superuser, as `ALTER ROLE {front} NOSUPERUSER` does. Have the server's administrator take from `{front}` the right to pass row rules by, as `ALTER ROLE {front} NOBYPASSRLS` does. Then run `up` again."
    );
    assert_eq!(rights, (whys, fix));
    let whys = json!([
        format!(
            "`{front}` is a member of a role that a row rule does not bind: `{owner}` owns tables of the database, whose row rules do not bind it"
        ),
        "`lock_timeout` is off, so that nothing ends such a wait",
    ]);
    let fix = format!(
        "Have the server's administrator end the membership of `{front}` in `{owner}`, as `REVOKE {owner} FROM {front}` does, or, where it is a member through another role, its membership in that one. Take `lock_timeout` out of the address, and out of the role's settings in this database, and give the role a limit, as `ALTER ROLE {front} SET lock_timeout = '10s'` does. Then run `up` again."
    );
    assert_eq!(member, (whys, fix));
}

/// A role whose connections are switched to another, and one that owns the tables, are refused by `up` with where to take the switch out, and with which address to give.
///
/// Scenario: the server holds a front's role of the test's own, whose setting in the database switches its connections to the tests' callers' role; `up`'s steps are taken; they are then taken with the migrations' database role as the front's, which the address names too, so that it made the tables and owns them.
///
/// Expected behavior:
/// - the first run is refused for the switch alone, and its fix says to take it out of the address and out of the settings of the role that logs in and of the database, and nothing of the address's user;
/// - the second is refused for the tables alone, and its fix says to give an address of another user, and a new database;
/// - each fix ends by saying to run `up` again.
#[tokio::test]
async fn a_switched_role_and_an_owner_are_refused_by_up_with_what_ends_that() {
    let front = planted();
    let test = made(&front).await;
    let owner = test.database().role();
    let name = test.name().to_owned();
    let other = TestDatabase::ROLES.callers;

    test.administered(format!(
        "GRANT {other} TO {front};
        ALTER ROLE {front} IN DATABASE {name} SET role = {other}"
    ))
    .await
    .unwrap();
    let switched = refused(&test, &front).await;
    let owns = refused(&test, &owner).await;
    test.administered(format!("DROP OWNED BY {front}; DROP ROLE {front}"))
        .await
        .unwrap();
    test.remove().await.unwrap();

    let whys = json!([format!(
        "its connections log in as `{front}` and are switched to `{other}`, and one statement switches them back"
    )]);
    let fix = format!(
        "Take the setting `role`, which switches the connections to another role, out of the address, and out of the settings of the role `{front}` and of the database. Then run `up` again."
    );
    assert_eq!(switched, (whys, fix));
    let whys = json!([format!(
        "`{owner}` owns tables of the database, whose row rules do not bind it"
    )]);
    let fix = "Give `up` an address that names a new, empty database, and as its user a role that is neither of the program's two, which then makes the tables and owns them. Then run `up` again.";
    assert_eq!(owns, (whys, fix.to_owned()));
}

/// A role that may log in, and lacks the right to connect to the database, is refused by its own name and not as the address's user, who was let in; and the grant that the fix says lets both roles in.
///
/// Scenario: the tests' superuser takes from every role the right to connect to a test database; `up`'s steps are taken for the tests' two roles by the address of the migrations' database role, which owns the database and so may connect still; the superuser then grants the two that right, as the fix says, and each begins a transaction there.
///
/// Expected behavior:
/// - `up` is refused `usage`, whose message and details name the first of the two roles, and whose details give the database and Postgres's code for a right that is not held, `42501`, and nothing else;
/// - its fix holds the one statement that grants both roles the right, with a placeholder for the database, and then says to run `up` again;
/// - no credentials file is made;
/// - after the grant each of the two is let in.
#[tokio::test]
async fn a_role_that_may_not_connect_to_the_database_is_refused_with_the_grant() {
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[callers, platform])
        .await
        .unwrap();
    let name = test.name().to_owned();
    test.administered(format!("REVOKE CONNECT ON DATABASE {name} FROM PUBLIC"))
        .await
        .unwrap();
    let given = Address::read(&address(&test)).unwrap();
    let file = std::env::temp_dir().join(format!("firstorder-up-{name}.toml"));

    let ended = steps(&file, TestDatabase::ROLES).done(&given).await;
    test.administered(format!(
        "GRANT CONNECT ON DATABASE {name} TO {callers}, {platform}"
    ))
    .await
    .unwrap();
    let mut let_in = Vec::new();
    for role in [callers, platform] {
        let begun = test.as_role(role).unwrap().begin().await;
        let_in.push(begun.map(drop));
    }
    test.remove().await.unwrap();

    let (code, message, fix, details) = parts(&ended.err().unwrap());
    assert_eq!(code, Code::Usage, "{message}");
    let said = "did not let the role `firstorder_test_callers` connect to it, which a part of the program logs in as.";
    assert!(message.contains(said), "{message}");
    assert_eq!(
        details,
        json!({
            "database": given.to_string(),
            "role": callers,
            "postgres_code": "42501",
        })
    );
    assert_eq!(
        fix,
        "Have the server's administrator let the program's two roles connect to the database, as `GRANT CONNECT ON DATABASE <database> TO firstorder_test_callers, firstorder_test_platform` does, or, where both may, take out of the address the setting that the server does not let them make; then run `up` again."
    );
    assert!(!file.exists());
    assert_eq!(let_in, [Ok(()), Ok(())]);
}
