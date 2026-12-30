// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows: access's tables keep each organisation's rows apart; its two database roles pass no row rule by, are granted what their calls need and nothing else, and are refused the rest, a change of the history of migrations among it; a run of the migrations not told both of their names is refused, and the store's manifest and its migrations say the keys that a run is told; a token's row takes a type's word alone, is an actor's or a pool's as its type says, and lasts as long as its type does; the store keeps a token by its hash alone, an actor kept as the release before keeps one is a person, an id or a token given again reads that another row holds it, and the store reads a database dropped since it opened as a connection gone.

use std::collections::BTreeSet;
use std::slice;

use access_domain::{Token, TokenType};
use access_ports::suite::{
    Stores, actor, at, email, keep_automations_token, keep_persons_token, keep_pools_token, token,
};
use access_ports::{Failure, Found, Store};
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use firstorder_access_infrastructure::{HISTORY, PostgresStore, bound, migrate};
use pg::{Failure as Postgres, StoreDatabase, TestDatabase, Unmigrated, catalogue, keyed};
use sqlx::AssertSqlSafe;

use crate::apart::{id, kept};

/// What access's migrations grant to anyone but the tables' owner, each a database role, a table and a privilege, in their order: what each store call of a database role needs, and nothing else.
const GRANTED: [(&str, &str, &str); 15] = [
    // The program's start, which reads whether the tables fit its migrations.
    (TestDatabase::ROLES.callers, "access_migrations", "SELECT"),
    // `actor`, as the first token keeps its person's actor.
    (TestDatabase::ROLES.callers, "actors", "INSERT"),
    // `actors`, as a request reads the policy in force; and `live` and `keep_token`, which
    // read a token's actor.
    (TestDatabase::ROLES.callers, "actors", "SELECT"),
    // `keep_grant`, as a member is given a role.
    (TestDatabase::ROLES.callers, "grants", "INSERT"),
    // `grants` and `grant`, as a caller's grants are read, and a grant to revoke.
    (TestDatabase::ROLES.callers, "grants", "SELECT"),
    // `token`, which reads whether the request's organisation was removed.
    (TestDatabase::ROLES.callers, "organisations", "SELECT"),
    // `revoke_grant`, as a grant is revoked.
    (TestDatabase::ROLES.callers, "revocations", "INSERT"),
    // `grants` and `grant`, which read whether a grant is revoked.
    (TestDatabase::ROLES.callers, "revocations", "SELECT"),
    // `keep_token`, as the first token is kept.
    (TestDatabase::ROLES.callers, "tokens", "INSERT"),
    // `token`, as a request's token is read; and `live`, as the first token asks whether
    // an owner holds one.
    (TestDatabase::ROLES.callers, "tokens", "SELECT"),
    // The program's start, which reads whether the tables fit its migrations.
    (TestDatabase::ROLES.platform, "access_migrations", "SELECT"),
    // `platform`, as the platform keeps its own actor.
    (TestDatabase::ROLES.platform, "actors", "INSERT"),
    // `platform`, which reads it back; and `actors`, as the platform reads the policy in force.
    (TestDatabase::ROLES.platform, "actors", "SELECT"),
    // `live_grants`, as the platform reads who holds `admin` at the organisation.
    (TestDatabase::ROLES.platform, "grants", "SELECT"),
    // `live_grants`, which reads whether a grant is revoked.
    (TestDatabase::ROLES.platform, "revocations", "SELECT"),
];

/// The store runs as the database role that a test makes it as, and as the callers' where the test names none.
///
/// Scenario: an empty database of access's shape is made with no database role named, one with the platform's named and one with the migrations'; a unit of the store on each, and one bound to no organisation, read the role that they run as.
///
/// Expected behavior:
/// - with none named, both run as the callers' database role; with one named, as that one.
#[tokio::test]
async fn the_store_runs_as_the_database_role_that_it_is_made_as() {
    let made = tokio::join!(
        Empty::create(),
        Empty::create_as(DatabaseRole::Platform),
        Empty::create_as(DatabaseRole::Migrations),
    );
    let mut ran = Vec::new();
    for made in <[_; 3]>::from(made) {
        let empty = made.unwrap();
        for mut unit in [empty.begin(at(0, 0)).await, empty.unbound().await] {
            let role: String = sqlx::query_scalar("SELECT current_user::text")
                .fetch_one(unit.connection())
                .await
                .unwrap();
            ran.push(role);
        }
        empty.remove().await.unwrap();
    }

    let (callers, platform) = (TestDatabase::ROLES.callers, TestDatabase::ROLES.platform);
    let owner = "firstorder_test_owner";
    assert_eq!(ran, [callers, callers, platform, platform, owner, owner]);
}

/// Access's migrations leave its two database roles passing no row rule by.
///
/// Scenario: on an empty database of access's shape, the catalogue is read for access's two database roles.
///
/// Expected behavior:
/// - the catalogue finds no flaw.
#[tokio::test]
async fn the_database_roles_pass_no_row_rule_by() {
    let empty = Empty::create().await.unwrap();

    let flaws = catalogue(
        empty.database(),
        &[TestDatabase::ROLES.callers, TestDatabase::ROLES.platform],
    )
    .await;
    empty.remove().await.unwrap();

    assert_eq!(flaws, Ok(vec![]));
}

/// Access's migrations keep each organisation's rows apart: every table but the list of organisations and the history carries the organisation's key `org`, under the row rule, first in each of its unique indexes and foreign keys, and no view or function runs with its owner's rights.
///
/// Scenario: on an empty database of access's shape, the catalogue is read for the key `org`, with `organisations` and the history named as carrying none.
///
/// Expected behavior:
/// - the catalogue finds no gap.
#[tokio::test]
async fn the_tables_keep_each_organisations_rows_apart() {
    let empty = Empty::create().await.unwrap();

    let gaps = keyed(empty.database(), "org", &["organisations", HISTORY]).await;
    empty.remove().await.unwrap();

    assert_eq!(gaps, Ok(vec![]));
}

/// Access's migrations grant each of its database roles what its store calls need, and nothing else: no other privilege, no other table and no column, and nothing to any other role or to every role.
///
/// Scenario: on an empty database of access's shape, every grant on a table of its schema, or on a column, to anyone but the table's owner is read from the catalogue.
///
/// Expected behavior:
/// - the grants are the list that names, for each, the store's call that needs it.
#[tokio::test]
async fn each_database_role_is_granted_what_its_calls_need_and_nothing_else() {
    let empty = Empty::create().await.unwrap();
    let grants = TestDatabase::grants(empty.database()).await.unwrap();
    empty.remove().await.unwrap();
    let granted: Vec<(String, String, String)> = GRANTED
        .iter()
        .map(|&(role, table, privilege)| (role.to_owned(), table.to_owned(), privilege.to_owned()))
        .collect();

    assert_eq!(grants, granted);
}

/// Each of access's database roles is refused, as a right not held, what it is not granted: the platform's, the tokens and the organisations, which its calls never reach; and either, a change of the history of migrations, which the migrations' database role alone writes.
///
/// Scenario: on an empty database of access's shape, the platform's database role reads a token, and asks in a unit whether an owner holds a live one; then the callers' database role and the platform's each delete the history's rows, and the platform's reads the organisations.
///
/// Expected behavior:
/// - each of the platform's calls is `Corrupt`, with the code of a right not held, `42501`;
/// - each change of the history, and the platform's read of the organisations, is refused with that code.
#[tokio::test]
async fn each_database_role_is_refused_what_it_is_not_granted() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    let store = empty.store();
    let read = store.token(&token(1).hash()).await.err();
    let unit = empty.begin(at(0, 0)).await;
    let asked = store
        .live(unit, slice::from_ref(&email("grace@example.com")))
        .await
        .err();
    let mut tables = Vec::new();
    for (role, statement) in [
        (DatabaseRole::Callers, format!("DELETE FROM {HISTORY}")),
        (DatabaseRole::Platform, format!("DELETE FROM {HISTORY}")),
        (
            DatabaseRole::Platform,
            "SELECT FROM organisations".to_owned(),
        ),
    ] {
        let mut reading = empty.as_role(role).begin().await.unwrap();
        let met = sqlx::query(AssertSqlSafe(statement))
            .execute(reading.connection())
            .await
            .err();
        drop(reading);
        tables.push(met.map(|error| TestDatabase::code(&Postgres::of(&error))));
    }
    empty.remove().await.unwrap();

    let refused = Some(Failure::Corrupt("Postgres failed with `42501`.".to_owned()));
    assert_eq!([read, asked], [refused.clone(), refused]);
    assert_eq!(tables, vec![Some("42501".to_owned()); 3]);
}

/// A run of access's migrations that is not told both of its database roles' names is refused, with what to tell it, and keeps nothing, so that a later run told them grants to them.
///
/// Scenario: on an empty database made with access's two database roles, access's migrations are run under their history, told no name, as a run by hand is; then told only the callers'; then told both, after which the callers' database role reads a token.
///
/// Expected behavior:
/// - each of the first two runs is refused by the migration that grants, with the code of a raised exception, `P0001`, and the sentence that says what to tell it; it keeps no table and no history;
/// - the third runs, and the callers' database role finds no token kept.
#[tokio::test]
async fn a_run_not_told_both_names_is_refused_and_keeps_nothing() {
    let made = StoreDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    let test = made.test();
    let untold = pg::migrate(test.database(), HISTORY, sqlx::migrate!(), &[]).await;
    let half = pg::migrate(
        test.database(),
        HISTORY,
        sqlx::migrate!(),
        &TestDatabase::ROLES.told()[..1],
    )
    .await;
    let tables = test.tables().await.unwrap();
    migrate(test.database(), TestDatabase::ROLES).await.unwrap();
    let found = PostgresStore::new(bound(made.served().clone(), &id("test")))
        .token(&token(1).hash())
        .await;
    made.remove().await.unwrap();

    let refused = Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "Access's migrations grant to the callers' database role and to the platform's, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which access's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    }));
    assert_eq!([untold, half], [refused.clone(), refused]);
    assert_eq!(tables, Vec::<String>::new());
    assert_eq!(found, Ok(Found::NotKept));
}

/// The manifest of access's store, whose `told` the check of the queries' descriptions reads.
const MANIFEST: &str = include_str!("../../Cargo.toml");

/// Access's manifest declares, and its migrations read, the keys of its two database roles that `migrate` tells them, and no other: those of `pg`'s `DatabaseRoles::told`, their one home.
///
/// Scenario: the keys of `DatabaseRoles::told` are taken; the store's manifest is read for the keys that it declares its migrations are told, and its migrations for the keys that they read.
///
/// Expected behavior:
/// - the manifest declares those keys, and the migrations read those keys.
#[test]
fn the_manifest_and_the_migrations_say_the_keys_that_migrate_tells() {
    let keys: BTreeSet<String> = TestDatabase::ROLES
        .told()
        .iter()
        .map(|&(key, _)| key.to_owned())
        .collect();

    let declared = pg::told_declared(MANIFEST);
    let read = pg::told_read(&sqlx::migrate!());

    assert_eq!([declared, read], [keys.clone(), keys]);
}

/// The store keeps a token by its hash alone: no column of its row, nor of its actor's, holds the token's text.
///
/// Scenario: an owner's token is kept in a unit, and every row of the tables `tokens` and `actors` is read back as the text of its JSON; the token's hash is written by Postgres as it writes the bytes of a row there.
///
/// Expected behavior:
/// - the token's row holds its hash;
/// - no row holds the token's text, nor its 43 characters and its checksum.
#[tokio::test]
async fn the_store_keeps_no_token_but_its_hash() {
    let empty = Empty::create().await.unwrap();
    kept(&empty, "acme", "grace@example.com", 1).await;
    let mut reading = empty.database().begin().await.unwrap();
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT row_to_json(tokens)::text FROM tokens
        UNION ALL SELECT row_to_json(actors)::text FROM actors",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap();
    let hash: String = sqlx::query_scalar("SELECT to_json($1::bytea)::text")
        .bind(token(1).hash().bytes().as_slice())
        .fetch_one(reading.connection())
        .await
        .unwrap();
    reading.finish().await.unwrap();
    empty.remove().await.unwrap();
    let written = token(1).written().to_owned();
    let characters = written.strip_prefix("fo_laptop_acme_").unwrap();

    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows.iter().any(|row| row.contains(&hash)), "{rows:?}");
    assert!(rows.iter().all(|row| !row.contains(characters)), "{rows:?}");
}

/// An actor kept as a release before this one keeps it, by its id and address alone, naming no kind and no organisation, is a person of `local`, the one organisation that every release before this one served.
///
/// Scenario: on a database of this release's tables, an actor is inserted by its id and its address, as the releases before the platform's actor inserted one.
///
/// Expected behavior:
/// - the insert keeps it, of the kind `person`, in the organisation `local`.
#[tokio::test]
async fn an_actor_kept_with_no_kind_is_a_person() {
    let empty = Empty::create().await.unwrap();
    let mut writing = empty.database().begin().await.unwrap();
    let kept: (String, String) = sqlx::query_as(
        "INSERT INTO actors (id, email)
        VALUES ('00000000-0000-0000-0000-000000000001', 'grace@example.com')
        RETURNING kind, org::text",
    )
    .fetch_one(writing.connection())
    .await
    .unwrap();
    writing.finish().await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(kept, ("person".to_owned(), "local".to_owned()));
}

/// A token's row takes a type's word alone, in the column that keeps its first name, `kind`.
///
/// Scenario: on a database of this release's tables, an actor is kept, and a token's row is inserted for it by hand with the type `phone`, which is no type's word, in the column `kind`.
///
/// Expected behavior:
/// - the insert is refused by the check `tokens_kind_check`, with the code of a check that a row breaks, `23514`.
#[tokio::test]
async fn a_tokens_row_takes_a_types_word_alone() {
    let empty = Empty::create().await.unwrap();
    let mut writing = empty.database().begin().await.unwrap();
    sqlx::query(
        "INSERT INTO actors (id, kind, email)
        VALUES ('00000000-0000-0000-0000-000000000001', 'person', 'grace@example.com')",
    )
    .execute(writing.connection())
    .await
    .unwrap();
    let refused = sqlx::query(
        "INSERT INTO tokens (hash, actor, kind, made, ends)
        VALUES (sha256('t'), '00000000-0000-0000-0000-000000000001', 'phone', now(), now() + interval '1 day')",
    )
    .execute(writing.connection())
    .await
    .unwrap_err();
    drop(writing);
    empty.remove().await.unwrap();

    let refused = refused.as_database_error().unwrap();
    assert_eq!(
        (refused.code().as_deref(), refused.constraint()),
        (Some("23514"), Some("tokens_kind_check"))
    );
}

/// Keeps, through the store, a laptop's token for Grace, a pool's for the pool `main` and an automation's for the actor 9, in `acme`, and returns each token's type and the seconds from when it was made to when it ends, as its row says.
async fn lasting(empty: &Empty) -> Vec<(String, i64)> {
    kept(empty, "acme", "grace@example.com", 2).await;
    let [pools, automations] = [TokenType::Pool, TokenType::Automation]
        .map(|r#type| Token::made(r#type, &id("acme"), &[2; 32]));
    empty.automation_in(&id("acme"), actor(9)).await;
    let unit = empty.begin(at(0, 0)).await;
    let main = "main".parse().unwrap();
    let unit = keep_pools_token(&empty.store(), unit, &main, &pools)
        .await
        .unwrap();
    let unit = keep_automations_token(&empty.store(), unit, actor(9), &automations)
        .await
        .unwrap();
    empty.finish(unit).await;
    let mut reading = empty.database().begin().await.unwrap();
    sqlx::query_as("SELECT kind, extract(epoch FROM ends - made)::bigint FROM tokens ORDER BY kind")
        .fetch_all(reading.connection())
        .await
        .unwrap()
}

/// A token's row is an actor's or a pool's, as its type says, and never both or neither, and lasts as long as its type does; one kept as the release before keeps it, naming no pool, is a laptop's; and one whose pool is no pool's id is corrupt.
///
/// Scenario: on a database of this release's tables, Grace's actor 1 is kept, then token rows are inserted by hand, each in a transaction of its own that is dropped: a laptop's with no actor and a pool, one with both, one with neither, a pool's with an actor and no pool, one with both and one with neither, and an automation's as the laptop's three; then a laptop's that names no pool; then the store keeps a laptop's token, a pool's and an automation's in the organisation `acme`; and last a pool's there, whose pool is `Main`, is kept by hand and read by the store.
///
/// Expected behavior:
/// - the first nine are refused by the check `tokens_kind_check`, with the code of a check that a row breaks, `23514`;
/// - the tenth is taken;
/// - the laptop's token that the store keeps ends 2,592,000 seconds after it was made, 30 days, and the pool's and the automation's 7,776,000, 90 days;
/// - the store's reading of the last is `Corrupt`.
#[tokio::test]
async fn a_tokens_row_is_an_actors_or_a_pools_as_its_type_says() {
    let empty = Empty::create().await.unwrap();
    let mut writing = empty.database().begin().await.unwrap();
    sqlx::query(
        "INSERT INTO actors (id, kind, email)
        VALUES ('00000000-0000-0000-0000-000000000001', 'person', 'grace@example.com')",
    )
    .execute(writing.connection())
    .await
    .unwrap();
    writing.finish().await.unwrap();
    let grace = Some("00000000-0000-0000-0000-000000000001");
    let mut met = Vec::new();
    for (kind, actor, pool) in [
        ("laptop", None, Some("main")),
        ("laptop", grace, Some("main")),
        ("laptop", None, None),
        ("pool", grace, None),
        ("pool", grace, Some("main")),
        ("pool", None, None),
        ("auto", None, Some("main")),
        ("auto", grace, Some("main")),
        ("auto", None, None),
        ("laptop", grace, None),
    ] {
        let mut writing = empty.database().begin().await.unwrap();
        let error = sqlx::query(
            "INSERT INTO tokens (hash, actor, pool, kind, made, ends)
            VALUES (sha256('t'), $1::uuid, $2, $3, now(), now() + interval '1 day')",
        )
        .bind(actor)
        .bind(pool)
        .bind(kind)
        .execute(writing.connection())
        .await
        .err();
        met.push(error.map(|error| {
            let error = error.into_database_error().unwrap();
            let code = error.code().as_deref().map(ToOwned::to_owned);
            (code, error.constraint().map(ToOwned::to_owned))
        }));
    }
    let lasting = lasting(&empty).await;
    let mut writing = empty.database().begin().await.unwrap();
    sqlx::query(
        "INSERT INTO tokens (org, hash, pool, kind, made, ends)
        VALUES ('acme', $1, 'Main', 'pool', now(), now() + interval '1 day')",
    )
    .bind(&token(1).hash().bytes()[..])
    .execute(writing.connection())
    .await
    .unwrap();
    writing.finish().await.unwrap();
    let read = empty.store().token(&token(1).hash()).await.err();
    empty.remove().await.unwrap();

    let refused = Some((
        Some("23514".to_owned()),
        Some("tokens_kind_check".to_owned()),
    ));
    let mut expected = vec![refused; 9];
    expected.push(None);
    assert_eq!(met, expected);
    assert_eq!(
        lasting,
        [
            ("auto".to_owned(), 7_776_000),
            ("laptop".to_owned(), 2_592_000),
            ("pool".to_owned(), 7_776_000)
        ]
    );
    assert_eq!(
        read,
        Some(Failure::Corrupt(
            "A token's pool, `Main`, does not read as a pool's id.".to_owned()
        ))
    );
}

/// An id or a token given again is corrupt with access's own sentence, which says that another row holds it, and not with the common reading's, which says that the rows break their bounds.
///
/// Scenario: a unit keeps Grace's actor as the id 1 and her token 1; a later unit asks for Alan's actor with the id 1; another keeps Ada's actor as the id 2 and the token 1 for her.
///
/// Expected behavior:
/// - Alan's actor is `Corrupt`, naming the key of the actors' ids, with access's sentence;
/// - Ada's token is `Corrupt`, naming the key of the tokens' hashes, with access's sentence.
#[tokio::test]
async fn an_id_or_a_token_given_again_reads_that_another_row_holds_it() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let ada = email("ada@example.com");
    kept(&empty, "acme", "grace@example.com", 1).await;

    let unit = empty.begin(at(1, 0)).await;
    let id = store
        .actor(unit, &email("alan@example.com"), actor(1))
        .await
        .err();
    let unit = empty.begin(at(2, 0)).await;
    let again = keep_persons_token(&store, unit, &ada, actor(2), &token(1))
        .await
        .err();
    empty.remove().await.unwrap();

    let said = "Another row already holds that id or that token, which its caller gave again.";
    assert_eq!(
        id,
        Some(Failure::Corrupt(format!(
            "A row of the unique key `actors_pkey` is already kept. {said}"
        )))
    );
    assert_eq!(
        again,
        Some(Failure::Corrupt(format!(
            "A row of the unique key `tokens_pkey` is already kept. {said}"
        )))
    );
}

/// A database dropped since the store opened it reads as a connection gone.
///
/// Scenario: the store's database is dropped, and a token is then read.
///
/// Expected behavior:
/// - the read is `Lost`.
#[tokio::test]
async fn a_database_dropped_since_the_store_opened_is_lost() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    empty.remove().await.unwrap();

    let read = store.token(&token(1).hash()).await.err();

    assert_eq!(read, Some(Failure::Lost));
}
