// SPDX-License-Identifier: Apache-2.0
//! What keeps a database's role from serving under a row rule, each reason planted on its own.

use std::process::Command;

use firstorder_pg::{Address, Database, Flaw, TestDatabase, Unready, unready};

use super::{BOUND, gone, ran};

/// Returns the name of a role of a test's own, which ends with `key` and which no other test makes.
fn planted(key: &str) -> String {
    let id = uuid::Uuid::new_v4().simple();
    format!("firstorder_planted_{id}_{key}")
}

/// Makes an empty test database, with the roles `roles` and the table `marks`, which the migrations' database role owns.
async fn made(roles: &[&str]) -> TestDatabase {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, roles)
        .await
        .unwrap();
    test.kept("CREATE TABLE marks (n integer)").await.unwrap();
    test
}

/// Returns what keeps `role` of `test` from serving.
async fn read(test: &TestDatabase, role: &str) -> Vec<Unready> {
    unready(&test.as_role(role).unwrap()).await.unwrap()
}

/// A role that a row rule binds, whose two waits are bounded and on whose connections no key is set, may serve; and a key set to the empty text is none, as a connection reads it once a bound transaction has ended.
///
/// Scenario: a test database is made with a named role, and is read as that role; then the role's own setting of the key there is made the empty text, and it is read again.
///
/// Expected behavior:
/// - neither reading gives a reason.
#[tokio::test]
async fn a_role_that_a_row_rule_binds_may_serve() {
    let test = made(&[BOUND]).await;

    let first = read(&test, BOUND).await;
    let name = test.name();
    ran(
        &test,
        format!("ALTER ROLE {BOUND} IN DATABASE {name} SET \"firstorder.key\" = ''"),
    )
    .await;
    let emptied = read(&test, BOUND).await;
    test.remove().await.unwrap();

    assert_eq!((first, emptied), (vec![], vec![]));
}

/// Each way that a role passes a row rule by keeps it from serving.
///
/// Scenario: a test database holds the table `marks` of the migrations' database role, and three roles of the test's own: one that is let bypass every rule, one that is made a superuser, and one that is made a member of the migrations' database role; it is read as each, and as the migrations' database role.
///
/// Expected behavior:
/// - each has one reason, the flaw of its own: it bypasses, is a superuser, is a member of a role that owns `marks`, or owns `marks`.
#[tokio::test]
async fn a_role_that_passes_a_row_rule_by_may_not_serve() {
    let names = ["bypasses", "superuser", "member"].map(planted);
    let [bypasses, superuser, member] = &names;
    let test = made(&[bypasses, superuser, member]).await;
    let owner = test.database().role();
    ran(
        &test,
        format!(
            "ALTER ROLE {bypasses} BYPASSRLS;
            ALTER ROLE {superuser} SUPERUSER;
            GRANT {owner} TO {member}"
        ),
    )
    .await;

    let mut reasons = Vec::new();
    for role in &names {
        reasons.push(read(&test, role).await);
    }
    reasons.push(unready(test.database()).await.unwrap());
    gone(test, &names).await;

    let owns = Flaw::Owns {
        role: owner,
        table: "marks".to_owned(),
    };
    let [bypasses, superuser, member] = names;
    let of = Box::new(owns.clone());
    assert_eq!(
        reasons,
        [
            Flaw::Bypasses { role: bypasses },
            Flaw::Superuser { role: superuser },
            Flaw::Member { role: member, of },
            owns,
        ]
        .map(|flaw| vec![Unready::Passes(flaw)])
    );
}

/// Connections that log in as one role and run as another may not serve, though a row rule binds both, since one statement sets a connection back to the login.
///
/// Scenario: a role of the test's own is made a member of the named role, and its own setting makes each of its connections in the test database run as that role; the database is read as it.
///
/// Expected behavior:
/// - the one reason is that it logs in as the test's own role and runs as the named one.
#[tokio::test]
async fn connections_that_run_as_another_role_than_their_login_may_not_serve() {
    let names = [planted("login")];
    let [login] = &names;
    let test = made(&[login, BOUND]).await;
    let name = test.name();
    ran(
        &test,
        format!(
            "GRANT {BOUND} TO {login};
            ALTER ROLE {login} IN DATABASE {name} SET role = {BOUND}"
        ),
    )
    .await;

    let reasons = read(&test, login).await;
    gone(test, &names).await;

    let [login] = names;
    let role = BOUND.to_owned();
    assert_eq!(reasons, [Unready::Switched { login, role }]);
}

/// A superuser's login is read as itself, though its address asks for another session's role: Postgres sets `session_authorization` itself as a login completes, over what a client sends as it opens, and says nothing of what was sent. So no login hides behind a role that a row rule binds.
///
/// Scenario: a role of the test's own is made a superuser; the test database is opened as it, by an address whose options set `session_authorization` to the named role, which a row rule binds; what keeps it from serving is read, and then the two roles that a connection of it shows.
///
/// Expected behavior:
/// - the server lets it in, and its one reason is that it is a superuser;
/// - the connection logged in as the test's own role, and runs as it.
#[tokio::test]
async fn a_superusers_login_that_asks_for_another_sessions_role_is_read_as_itself() {
    let names = [planted("session")];
    let [login] = &names;
    let test = made(&[login, BOUND]).await;
    ran(&test, format!("ALTER ROLE {login} SUPERUSER")).await;
    let mut command = Command::new("firstorder");
    test.hand_to(&mut command, "ADDRESS");
    let given = command.get_envs().find_map(|(_, value)| value?.to_str());
    let given = given.unwrap();
    let joined = if given.contains('?') { '&' } else { '?' };
    let asking = format!("{given}{joined}options[session_authorization]={BOUND}");
    let address = Address::read(&asking).unwrap().with_user(login).unwrap();

    let database = Database::open(&address).await.unwrap();
    let reasons = unready(&database).await.unwrap();
    let mut reading = database.begin().await.unwrap();
    let shown: (String, String) = sqlx::query_as("SELECT session_user::text, current_user::text")
        .fetch_one(reading.connection())
        .await
        .unwrap();
    drop(reading);
    gone(test, &names).await;

    let [login] = names;
    assert_eq!(shown, (login.clone(), login.clone()));
    let superuser = Flaw::Superuser { role: login };
    assert_eq!(reasons, [Unready::Passes(superuser)]);
}

/// A key that is set as a connection opens, and each of the two timeouts that is off, keep a role from serving, and are told together, in one order, with the key itself nowhere.
///
/// Scenario: the named role's own settings in the test database set the key to `acme`, then unset it and turn the wait for a lock off, then set that and turn the idle transaction's off, and then do all three; the database is read as the role after each.
///
/// Expected behavior:
/// - each of the first three readings gives its own reason alone;
/// - the last gives the three, the key first and then the two timeouts, the lock's first;
/// - no reason holds `acme`.
#[tokio::test]
async fn a_key_that_is_set_and_a_timeout_that_is_off_are_told_together() {
    let test = made(&[BOUND]).await;
    let set = format!("ALTER ROLE {BOUND} IN DATABASE {} SET", test.name());
    let key = format!("{set} \"firstorder.key\" = 'acme';");
    let lock = format!("{set} lock_timeout = 0;");
    let idle = format!("{set} idle_in_transaction_session_timeout = 0;");
    let plants = [
        key.clone(),
        format!("{set} \"firstorder.key\" = ''; {lock}"),
        format!("{set} lock_timeout = 1000; {idle}"),
        format!("{key} {lock}"),
    ];

    let mut reasons = Vec::new();
    for plant in plants {
        ran(&test, plant).await;
        reasons.push(read(&test, BOUND).await);
    }
    test.remove().await.unwrap();

    let off = |setting| Unready::Unlimited { setting };
    let [lock, idle] = [
        off("lock_timeout"),
        off("idle_in_transaction_session_timeout"),
    ];
    let expected = [
        vec![Unready::KeySet],
        vec![lock.clone()],
        vec![idle.clone()],
        vec![Unready::KeySet, lock, idle],
    ];
    assert_eq!(reasons, expected);
    assert!(!format!("{reasons:?}").contains("acme"));
}
