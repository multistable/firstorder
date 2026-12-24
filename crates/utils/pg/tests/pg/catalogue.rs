// SPDX-License-Identifier: Apache-2.0
//! The catalogue check: what lets a role that a row rule is to bind pass it by.

use firstorder_pg::{Flaw, TestDatabase, catalogue};
use sqlx::AssertSqlSafe;
use uuid::Uuid;

/// The role that the tests name, which a row rule is to bind.
const BOUND: &str = "firstorder_test_bound";

/// A role that the test database makes for a name passes no rule by, on a database whose tables the migrations' role owns.
///
/// Scenario: on an empty database, a named role is made, and the migrations' role makes a table; the catalogue is read for that role.
///
/// Expected behavior:
/// - it finds no flaw.
#[tokio::test]
async fn a_role_made_for_a_name_passes_no_rule_by() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    test.kept("CREATE TABLE marks (n integer)").await.unwrap();

    let flaws = catalogue(test.database(), &[BOUND]).await;
    test.remove().await.unwrap();

    assert_eq!(flaws, Ok(vec![]));
}

/// Each way that a role passes a rule by is a flaw: a member of the migrations' role, a role that owns a table, one that may bypass every rule, a superuser, and a role that the server does not hold.
///
/// Scenario: on an empty database, where the migrations' role makes the table `marks` and the superuser the table `theirs`, the superuser plants five roles: a member of the migrations' role, the owner of `theirs`, one that bypasses every rule, a superuser, and one that it then drops. The catalogue is read for the first two, then the next two, then the last and a role that the test database made for a name.
///
/// Expected behavior:
/// - the member is a member of the migrations' role, which owns `marks`, and the owner owns `theirs`;
/// - of the next two, one bypasses, and one is a superuser;
/// - the dropped role is absent, and the named role has no flaw.
#[tokio::test]
async fn each_way_that_a_role_passes_a_rule_by_is_a_flaw() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    test.kept("CREATE TABLE marks (n integer)").await.unwrap();
    let planted = format!("firstorder_planted_{}", Uuid::new_v4().simple());
    let [member, owner, bypasses, superuser, absent] =
        ["member", "owner", "bypasses", "superuser", "absent"]
            .map(|role| format!("{planted}_{role}"));
    let planting = format!(
        "CREATE ROLE {member} IN ROLE firstorder_test_owner;
        CREATE ROLE {owner};
        CREATE TABLE theirs (n integer);
        ALTER TABLE theirs OWNER TO {owner};
        CREATE ROLE {bypasses} BYPASSRLS;
        CREATE ROLE {superuser} SUPERUSER;
        CREATE ROLE {absent};
        DROP ROLE {absent};"
    );
    run(&test, planting).await;

    let first = catalogue(test.database(), &[&member, &owner]).await;
    let second = catalogue(test.database(), &[&bypasses, &superuser]).await;
    let third = catalogue(test.database(), &[&absent, BOUND]).await;
    run(
        &test,
        format!("DROP OWNED BY {owner}; DROP ROLE {member}, {owner}, {bypasses}, {superuser};"),
    )
    .await;
    test.remove().await.unwrap();

    assert_eq!(
        first,
        Ok(vec![
            Flaw::Member {
                role: member,
                of: Box::new(Flaw::Owns {
                    role: "firstorder_test_owner".to_owned(),
                    table: "marks".to_owned()
                })
            },
            Flaw::Owns {
                role: owner,
                table: "theirs".to_owned()
            },
        ])
    );
    assert_eq!(
        second,
        Ok(vec![
            Flaw::Bypasses { role: bypasses },
            Flaw::Superuser { role: superuser },
        ])
    );
    assert_eq!(third, Ok(vec![Flaw::Absent { role: absent }]));
}

/// A role that is a member of a superuser, or of a role that may bypass every rule, directly or through another role, is flawed as that role is: as either, it reads every row that the rule keeps from it.
///
/// Scenario: on an empty database, made with a named role of its own, the table `marks` holds two rows under a rule that is enabled with no policy, and every role may read it; the superuser plants a superuser, a role that bypasses every rule and a third role that is neither, makes the named role a member of the one that bypasses and of the third, and the third a member of the superuser. The catalogue is read for the named role; then, as that role, `marks` is counted, and counted again after it sets its role to the superuser, and in another transaction to the one that bypasses.
///
/// Expected behavior:
/// - the named role is a member of the one that bypasses, and of the superuser, and of nothing else that is flawed;
/// - as itself it reads no row, and as either of the two it reads both.
#[tokio::test]
async fn a_member_of_a_superuser_or_of_a_role_that_bypasses_is_flawed_as_that_role_is() {
    let planted = format!("firstorder_planted_{}", Uuid::new_v4().simple());
    let heir = format!("{planted}_heir");
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[&heir])
        .await
        .unwrap();
    test.kept(
        "CREATE TABLE marks (n integer);
        INSERT INTO marks VALUES (1), (2);
        ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
        GRANT SELECT ON marks TO PUBLIC;",
    )
    .await
    .unwrap();
    let [bypasser, between, superuser] =
        ["bypasser", "between", "superuser"].map(|role| format!("{planted}_{role}"));
    run(
        &test,
        format!(
            "CREATE ROLE {bypasser} BYPASSRLS;
            CREATE ROLE {between};
            CREATE ROLE {superuser} SUPERUSER;
            GRANT {bypasser}, {between} TO {heir};
            GRANT {superuser} TO {between};"
        ),
    )
    .await;

    let flaws = catalogue(test.database(), &[&heir]).await;
    let served = test.as_role(&heir).unwrap();
    let mut counts = Vec::new();
    for becomes in [None, Some(&superuser), Some(&bypasser)] {
        let mut reading = served.begin().await.unwrap();
        if let Some(role) = becomes {
            sqlx::raw_sql(AssertSqlSafe(format!("SET LOCAL ROLE {role}")))
                .execute(reading.connection())
                .await
                .unwrap();
        }
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM marks")
            .fetch_one(reading.connection())
            .await
            .unwrap();
        drop(reading);
        counts.push(count);
    }
    run(
        &test,
        format!("DROP ROLE {heir}, {between}, {bypasser}, {superuser};"),
    )
    .await;
    test.remove().await.unwrap();

    assert_eq!(
        flaws,
        Ok(vec![
            Flaw::Member {
                role: heir.clone(),
                of: Box::new(Flaw::Bypasses { role: bypasser }),
            },
            Flaw::Member {
                role: heir,
                of: Box::new(Flaw::Superuser { role: superuser }),
            },
        ])
    );
    assert_eq!(counts, [0, 2, 2]);
}

/// Runs `statements` in one transaction of the tests' superuser, and keeps it.
async fn run(test: &TestDatabase, statements: String) {
    let mut transaction = test.superuser().begin().await.unwrap();
    sqlx::raw_sql(AssertSqlSafe(statements))
        .execute(transaction.connection())
        .await
        .unwrap();
    transaction.finish().await.unwrap();
}
