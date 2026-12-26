// SPDX-License-Identifier: Apache-2.0
//! A store's test database: the database role that it is handed out as, whether a test names one or not, and the refusal of a test whose name says another.

use std::thread;

use firstorder_pg::{Database, DatabaseRole, NotMade, StoreDatabase, TestDatabase};
use tokio::runtime::Builder;

/// Returns the role that a transaction of `database` runs as, and how many rows of the table `marks` it reads.
async fn seen(database: &Database) -> (String, i64) {
    let mut reading = database.begin().await.unwrap();
    sqlx::query_as("SELECT current_user::text, (SELECT count(*) FROM marks)")
        .fetch_one(reading.connection())
        .await
        .unwrap()
}

/// A store's test database is handed out as the callers' database role where a test names none, and as the one that it names where it does; a row rule binds the callers' and the platform's, and not the migrations'.
///
/// Scenario: a store's test database is made with no database role named, and one with each of the three named; on each, the table `marks` holds two rows under a row rule with no policy, which lets no bound role read a row, and both roles may read it; the handle of the store's database role reads its own role and counts the rows, and so does the handle of each of the three on the first.
///
/// Expected behavior:
/// - made with none named, the store's is the callers' database role, and reads no row;
/// - made with one named, the store's is that one: the callers' and the platform's read no row, and the migrations' both;
/// - the first hands out each of the three as itself, whatever the store runs as.
#[tokio::test]
async fn a_stores_database_is_the_callers_unless_a_test_names_another() {
    let timeouts = TestDatabase::TIMEOUTS;
    let every = [
        DatabaseRole::Callers,
        DatabaseRole::Platform,
        DatabaseRole::Migrations,
    ];
    let made = tokio::join!(
        StoreDatabase::create(timeouts),
        StoreDatabase::create_as(timeouts, every[0]),
        StoreDatabase::create_as(timeouts, every[1]),
        StoreDatabase::create_as(timeouts, every[2]),
    );
    let made = <[_; 4]>::from(made).map(Result::unwrap);
    let mut served = Vec::new();
    for store in &made {
        store
            .test()
            .kept(
                "CREATE TABLE marks (n integer);
                INSERT INTO marks VALUES (1), (2);
                ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
                GRANT SELECT ON marks TO firstorder_test_callers, firstorder_test_platform",
            )
            .await
            .unwrap();
        served.push(seen(store.served()).await);
    }
    let mut handed = Vec::new();
    for role in every {
        handed.push(seen(&made[0].as_role(role)).await);
    }
    for store in made {
        store.remove().await.unwrap();
    }

    let callers = ("firstorder_test_callers".to_owned(), 0);
    let each = [
        callers.clone(),
        ("firstorder_test_platform".to_owned(), 0),
        ("firstorder_test_owner".to_owned(), 2),
    ];
    assert_eq!(served[0], callers);
    assert_eq!(served[1..], each);
    assert_eq!(handed, each);
}

/// Makes a store's test database as `role` on a thread of the name `test`, as the runner names a test's, drops it, and returns why it was not made; the words of the panic where the call panicked.
fn made_in(test: &str, role: DatabaseRole) -> Result<Result<(), NotMade>, String> {
    let made = thread::Builder::new()
        .name(test.to_owned())
        .spawn(move || {
            let runtime = Builder::new_current_thread().enable_all().build().unwrap();
            runtime.block_on(async {
                let store = StoreDatabase::create_as(TestDatabase::TIMEOUTS, role).await?;
                store.remove().await.map_err(NotMade::Failed)
            })
        })
        .unwrap();
    made.join()
        .map_err(|panic| *panic.downcast::<String>().unwrap())
}

/// A test whose name says that it runs the store as one database role, and which runs it as another, fails before it holds anything: so a clause held twice is held as both roles, or not at all.
///
/// Scenario: a test whose name ends by saying each of the three database roles in turn runs its store as the next of them, as one that says the callers' does as the tables' owner, or the other way round; then one that says the migrations' runs its store as it.
///
/// Expected behavior:
/// - each of the three fails, naming the test, what it says and what it does;
/// - the last is given its database.
#[test]
fn a_test_that_says_one_database_role_and_runs_as_another_fails() {
    let refused = [
        ("callers", DatabaseRole::Migrations),
        ("platforms", DatabaseRole::Callers),
        ("migrations", DatabaseRole::Callers),
    ]
    .map(|(says, role)| {
        made_in(
            &format!("suite::a_clause_as_the_{says}_database_role"),
            role,
        )
    });
    let given = made_in(
        "suite::a_clause_as_the_migrations_database_role",
        DatabaseRole::Migrations,
    );

    let words = [
        ("callers", "Callers", "Migrations"),
        ("platforms", "Platform", "Callers"),
        ("migrations", "Migrations", "Callers"),
    ]
    .map(|(says, said, ran)| {
        Err(format!(
            "The test `suite::a_clause_as_the_{says}_database_role` says that it runs the store as {said}, and runs it as {ran}."
        ))
    });
    assert_eq!(refused, words);
    assert_eq!(given, Ok(Ok(())));
}
