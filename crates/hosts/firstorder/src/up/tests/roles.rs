// SPDX-License-Identifier: Apache-2.0
//! What `up` says, by its own steps, of a role that a part logs in as and that may not serve, or may not connect to the database, each reason planted on a database of the tests' server: `up` names the two roles itself, so a person mends the role, and no address.

use pg::{Address, DatabaseRoles, TestDatabase};
use serde_json::json;
use wire::Code;

use super::steps;
use crate::handed::address;
use crate::refused::parts;

/// What is planted before one run of `up`'s steps: the role that the front logs in as; the statements that an administrator runs, the first of which do what the fix of the run before said; why the front may not serve then; and what the fix says of it.
struct Plant<'a> {
    /// The role that the front logs in as.
    front: &'a str,
    /// What the tests' superuser runs.
    change: String,
    /// The one reason.
    why: String,
    /// The fix, but its last sentence.
    fix: String,
}

/// Returns the plants, in their order, for the front's role `front` in the database `name`, whose tables the role `owner` owns, and whose connections the fourth switches to the role `other`.
fn plants<'a>(front: &'a str, owner: &'a str, other: &str, name: &str) -> [Plant<'a>; 6] {
    let there = format!("ALTER ROLE {front} IN DATABASE {name}");
    [
        Plant {
            front,
            change: format!("ALTER ROLE {front} BYPASSRLS"),
            why: format!("`{front}` may pass every row rule by"),
            fix: format!(
                "Have the server's administrator take from `{front}` the right to pass row rules by, as `ALTER ROLE {front} NOBYPASSRLS` does."
            ),
        },
        Plant {
            front,
            change: format!("ALTER ROLE {front} NOBYPASSRLS; ALTER ROLE {front} SUPERUSER"),
            why: format!("`{front}` is a superuser, whom no row rule binds"),
            fix: format!(
                "Have the server's administrator make `{front}` no superuser, as `ALTER ROLE {front} NOSUPERUSER` does."
            ),
        },
        Plant {
            front,
            change: format!("ALTER ROLE {front} NOSUPERUSER; GRANT {owner} TO {front}"),
            why: format!(
                "`{front}` is a member of a role that a row rule does not bind: `{owner}` owns tables of the database, whose row rules do not bind it"
            ),
            fix: format!(
                "Have the server's administrator end the membership of `{front}` in `{owner}`, as `REVOKE {owner} FROM {front}` does, or, where it is a member through another role, its membership in that one."
            ),
        },
        Plant {
            front,
            change: format!(
                "REVOKE {owner} FROM {front}; GRANT {other} TO {front}; {there} SET role = {other}"
            ),
            why: format!(
                "its connections log in as `{front}` and are switched to `{other}`, and one statement switches them back"
            ),
            fix: format!(
                "Take the setting `role`, which switches the connections to another role, out of the address, and out of the settings of the role `{front}` and of the database."
            ),
        },
        Plant {
            front,
            change: format!("{there} RESET role; {there} SET lock_timeout = 0"),
            why: "`lock_timeout` is off, so that nothing ends such a wait".to_owned(),
            fix: format!(
                "Take `lock_timeout` out of the address, and out of the role's settings in this database, and give the role a limit, as `ALTER ROLE {front} SET lock_timeout = '10s'` does."
            ),
        },
        Plant {
            front: owner,
            change: format!("DROP OWNED BY {front}; DROP ROLE {front}"),
            why: format!("`{owner}` owns tables of the database, whose row rules do not bind it"),
            fix: "Give `up` an address that names a new, empty database, and as its user a role that is neither of the program's two, which then makes the tables and owns them.".to_owned(),
        },
    ]
}

/// A role that `up` finds on the server, and that may not serve, is refused with what is to be taken from the role, and a person who does it is not refused for that again.
///
/// Scenario: the server holds a front's role of the test's own; before each run of `up`'s steps on one database, by the address of the migrations' database role, the tests' superuser changes that role: it lets it pass every row rule by; then does what the last fix said, and makes it a superuser; the same again, and makes it a member of the migrations' database role, which owns the tables; the same again, and has its connections switched to the tests' callers' role; and then takes the switch out, and turns its wait for a lock off there. The last run is for the migrations' database role as the front's, which the address names too.
///
/// Expected behavior:
/// - each run is refused `usage`, for the front, with the role that the front logs in as, and with the one reason that was planted last, so that what the fix before said had ended the one before;
/// - each fix says what is to be done of that role, or for the one that owns the tables which address to give in place of this one, and then to run `up` again; none but that one names a user of the address.
#[tokio::test]
async fn a_role_that_may_not_serve_is_refused_by_up_with_what_ends_that() {
    let front = format!("firstorder_planted_{:016x}", getrandom::u64().unwrap());
    let DatabaseRoles {
        callers: other,
        platform,
    } = TestDatabase::ROLES;
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[&front, other, platform])
        .await
        .unwrap();
    let owner = test.database().role();
    let given = Address::read(&address(&test)).unwrap();
    let file = std::env::temp_dir().join("firstorder-no-such-folder/file");

    let mut runs = Vec::new();
    for plant in plants(&front, &owner, other, test.name()) {
        test.administered(plant.change).await.unwrap();
        let roles = DatabaseRoles {
            callers: plant.front,
            platform,
        };
        let ended = steps(&file, roles).done(&given).await;
        runs.push((
            plant.front,
            plant.why,
            plant.fix,
            ended.err().map(|refused| parts(&refused)),
        ));
    }
    test.remove().await.unwrap();

    for (role, why, mend, refused) in runs {
        let (code, message, fix, details) = refused.expect(&why);
        assert_eq!(code, Code::Usage, "{message}");
        assert_eq!(details["part"], "front", "{message}");
        assert_eq!(details["role"], role, "{message}");
        assert_eq!(details["reasons"], json!([why]), "{message}");
        assert_eq!(fix, format!("{mend} Then run `up` again."));
    }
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
