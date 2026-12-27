// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of the row rule and the grants: the board's two database roles pass no row rule by; every table of the board's keeps each organisation's rows apart, and the platform's database role alone reads every organisation's head and the newest number of its inbox, where its transaction is bound to none; each database role is granted what its calls need and nothing else, and is refused the rest, the history of migrations among it; the callers' keep the kinds of the board's own commands, and a grant's two, alone; a run of the migrations not told both of their names is refused and keeps nothing; and the store's manifest and its migrations say the keys that a run is told.

use std::collections::{BTreeMap, BTreeSet};

use board_ports::suite::{board, organisation};
use board_ports::{Failure, Store};
use firstorder_board_infrastructure::testing::{DatabaseRole, Empty, bound_to};
use firstorder_board_infrastructure::{HISTORY, PostgresStore, migrate};
use pg::{
    Across, Bound, Failure as Postgres, TestDatabase, Transaction, Unmigrated, catalogue,
    keyed_across,
};
use sqlx::AssertSqlSafe;
use wire::log::Event;

/// The callers' database role, as the test database names it.
const CALLERS: &str = TestDatabase::ROLES.callers;

/// The platform's database role, as the test database names it.
const PLATFORM: &str = TestDatabase::ROLES.platform;

/// The board's two database roles, each by its name and as the test database gives it.
const ROLES: [(&str, DatabaseRole); 2] = [
    (CALLERS, DatabaseRole::Callers),
    (PLATFORM, DatabaseRole::Platform),
];

/// The tables of the board's, in their order.
const TABLES: [&str; 9] = [
    "arrivals", "boards", "cards", "events", "head", "inbox", "keys", "links", "policies",
];

/// What the board's migrations grant to anyone but the tables' owner, each a database role, a table, or a column of one, and a privilege, in their order: what the store's calls that each database role is to make use, and nothing else.
const GRANTED: [(&str, &str, &str); 42] = [
    // `keep_arrivals`, which makes an organisation's row with its first arrival, locks it, and moves it on.
    (CALLERS, "arrivals", "INSERT"),
    (CALLERS, "arrivals", "SELECT"),
    (CALLERS, "arrivals", "UPDATE"),
    // `keep_policy`, which keeps a board that the policy names.
    (CALLERS, "boards", "INSERT"),
    // `lock_board`, which locks the row, `keep_policy`, which finds a board kept already, and `append`, whose move of the next number reads it.
    (CALLERS, "boards", "SELECT"),
    // `lock_board`, which locks the row, and `append`, which moves its next number on.
    (CALLERS, "boards", "UPDATE"),
    // `append`, which keeps a card that a line creates.
    (CALLERS, "cards", "INSERT"),
    // `lock`, `read_card`, `read_numbered`, `facts`, which counts a board's cards, and `append`, which reads a card's revision.
    (CALLERS, "cards", "SELECT"),
    // `lock`, which locks the row, and `append`, which moves its revision on.
    (CALLERS, "cards", "UPDATE"),
    // `append`, of the kinds of the board's own commands, and a grant's two, alone.
    (CALLERS, "events", "INSERT"),
    // `lock`, `lines`, `facts`, `read_card`, `follow`, and `append`, which reads the digest of the line before its own.
    (CALLERS, "events", "SELECT"),
    // `append`, which makes an organisation's head with its first line.
    (CALLERS, "head", "INSERT"),
    // `append` and `follow`.
    (CALLERS, "head", "SELECT"),
    // `append`, which moves the head on.
    (CALLERS, "head", "UPDATE"),
    // `keep_arrivals`: every column but the time at which an arrival was taken, and of these it reads the two that tell a repeat.
    (CALLERS, "inbox.body", "INSERT"),
    (CALLERS, "inbox.key", "INSERT"),
    (CALLERS, "inbox.key", "SELECT"),
    (CALLERS, "inbox.kind", "INSERT"),
    (CALLERS, "inbox.number", "INSERT"),
    (CALLERS, "inbox.org", "INSERT"),
    (CALLERS, "inbox.org", "SELECT"),
    (CALLERS, "inbox.trace", "INSERT"),
    // `keep_receipt`.
    (CALLERS, "keys", "INSERT"),
    // `receipt`.
    (CALLERS, "keys", "SELECT"),
    // `append`, of a line that removes a link.
    (CALLERS, "links", "DELETE"),
    // `append`, of a line that adds a link.
    (CALLERS, "links", "INSERT"),
    // `linked`, and `append`, which finds the link that a line removes, or writes again.
    (CALLERS, "links", "SELECT"),
    // `append`, of a line that adds a link of an id kept already.
    (CALLERS, "links", "UPDATE"),
    // `keep_policy`.
    (CALLERS, "policies", "INSERT"),
    // `policy`, as a request reads the policy in force, and `keep_policy`, which numbers the next.
    (CALLERS, "policies", "SELECT"),
    // The cell's side's `newest_arrivals`.
    (PLATFORM, "arrivals", "SELECT"),
    // `lock`, which locks a card's row, and `append`, which reads its revision and names its board in each line.
    (PLATFORM, "cards", "SELECT"),
    // `lock`, which locks a card's row, and `append`, which moves its revision on.
    (PLATFORM, "cards", "UPDATE"),
    // `append`, of the platform's own commands and the engine's kinds.
    (PLATFORM, "events", "INSERT"),
    // `lock` and `lines`, which read a card's lines, `follow`, and `append`, which reads the digest of the line before its own.
    (PLATFORM, "events", "SELECT"),
    // `append`, which makes an organisation's head with its first line.
    (PLATFORM, "head", "INSERT"),
    // `follow`, `append`, whose move of the head reads it, and the cell's side's `heads`.
    (PLATFORM, "head", "SELECT"),
    // `append`, which moves the head on.
    (PLATFORM, "head", "UPDATE"),
    // `next_arrival`, and `take_arrival`, which finds the row that it marks.
    (PLATFORM, "inbox", "SELECT"),
    // `take_arrival`, which empties the body and marks the time, and changes nothing else.
    (PLATFORM, "inbox.body", "UPDATE"),
    (PLATFORM, "inbox.taken_at", "UPDATE"),
    // `policy`, as the engine reads the policy in force.
    (PLATFORM, "policies", "SELECT"),
];

/// The tables that the platform's database role reads, in their order: no board, receipt or link, which none of its calls reads.
const THE_PLATFORMS: [&str; 6] = ["arrivals", "cards", "events", "head", "inbox", "policies"];

/// The tables that hold one row for each organisation, whose number the platform's database role reads of every one, bound to none.
const ACROSS: [&str; 2] = ["arrivals", "head"];

/// The kinds that only the engine writes, flow's own: a turn's lines, an attempt's, the program's hand-on and what the engine found of a pull.
const THE_ENGINES: [&str; 10] = [
    "turn.started",
    "attempt.lost",
    "turn.stopping",
    "turn.ended",
    "card.handed_on",
    "pull.opened",
    "pull.merged",
    "pull.closed",
    "attempt.claimed",
    "attempt.started",
];

/// Every grant that the catalogue holds on a table of the schema `public`, or on one of its columns, to anyone but the table's owner: its grantee, `PUBLIC` where it is every role, the table, followed by `.` and the column for a column's, and the privilege, in that order.
const GRANTS: &str = "SELECT coalesce(r.rolname::text, 'PUBLIC'), c.relname::text, a.privilege_type
    FROM pg_class c JOIN pg_namespace s ON s.oid = c.relnamespace
    CROSS JOIN LATERAL aclexplode(c.relacl) a LEFT JOIN pg_roles r ON r.oid = a.grantee
    WHERE s.nspname = 'public' AND a.grantee <> c.relowner
    UNION ALL
    SELECT coalesce(r.rolname::text, 'PUBLIC'), c.relname || '.' || t.attname, a.privilege_type
    FROM pg_attribute t JOIN pg_class c ON c.oid = t.attrelid
    JOIN pg_namespace s ON s.oid = c.relnamespace
    CROSS JOIN LATERAL aclexplode(t.attacl) a LEFT JOIN pg_roles r ON r.oid = a.grantee
    WHERE s.nspname = 'public' AND a.grantee <> c.relowner
    ORDER BY 1, 2, 3";

/// A row of `acme` in each of the board's tables, kept by hand as the migrations' database role: its board `main`, its card 1 on it, a line on the card, its head, a receipt, a link, a policy and an arrival with its number.
const ACME: &str = "INSERT INTO arrivals (org, number) VALUES ('acme', 1);
    INSERT INTO inbox (org, number, kind, key, body) VALUES ('acme', 1, 'claimed', 'k', '{}');
    INSERT INTO boards (org, id, next_number) VALUES ('acme', 'main', 2);
    INSERT INTO cards (org, id, board, number, revision)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 'main', 1, 1);
    INSERT INTO events (org, seq, card, revision, board, at, actor, via, kind, v, body, policy,
            digest, salt)
        VALUES ('acme', 1, '00000000-0000-0000-0000-000000000001', 1, 'main', now(),
            '00000000-0000-0000-0000-000000000009', 'laptop', 'card.created', 1, '{}', 1,
            decode(repeat('00', 32), 'hex'), decode(repeat('00', 16), 'hex'));
    INSERT INTO head (org, seq) VALUES ('acme', 1);
    INSERT INTO keys (org, actor, key, card, command, receipt, at)
        VALUES ('acme', '00000000-0000-0000-0000-000000000009', 'k',
            '00000000-0000-0000-0000-000000000001', '{}', '{}', now());
    INSERT INTO links (org, card, link, form, locator)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001',
            '00000000-0000-0000-0000-000000000002', 'address', '\"https://example.com\"');
    INSERT INTO policies (org, number, files) VALUES ('acme', 1, '{}');";

/// The board's migrations leave its two database roles passing no row rule by.
///
/// Scenario: on an empty database of the board's shape, the catalogue is read for the board's two database roles.
///
/// Expected behavior:
/// - the catalogue finds no flaw.
#[tokio::test]
async fn the_database_roles_pass_no_row_rule_by() {
    let empty = Empty::create().await.unwrap();

    let flaws = catalogue(empty.database(), &[CALLERS, PLATFORM]).await;
    empty.remove().await.unwrap();

    assert_eq!(flaws, Ok(vec![]));
}

/// The board's migrations keep each organisation's rows apart: every table but the history carries the organisation's key `org`, under the row rule, first in each of its unique indexes and foreign keys, no view or function runs with its owner's rights, and the one read across organisations is the platform's of the head and of the inbox's newest number.
///
/// Scenario: on an empty database of the board's shape, the catalogue is read for the key `org`, with the history named as carrying none, and the read of `arrivals` and `head` for the platform's database role named.
///
/// Expected behavior:
/// - the catalogue finds no gap.
#[tokio::test]
async fn the_tables_keep_each_organisations_rows_apart_and_the_platform_alone_reads_every_head() {
    let empty = Empty::create().await.unwrap();
    let read = Across {
        tables: &ACROSS,
        role: PLATFORM,
    };

    let gaps = keyed_across(empty.database(), "org", &[HISTORY], read).await;
    empty.remove().await.unwrap();

    assert_eq!(gaps, Ok(vec![]));
}

/// The board's migrations grant each of its database roles what its store calls need, and nothing else: no other privilege, no other table and no other column, and nothing to any other role or to every role.
///
/// Scenario: on an empty database of the board's shape, every grant on a table of its schema, or on a column, to anyone but the table's owner is read from the catalogue.
///
/// Expected behavior:
/// - the grants are the list that names, for each, the store's call that needs it.
#[tokio::test]
async fn each_database_role_is_granted_what_its_calls_need_and_nothing_else() {
    let empty = Empty::create().await.unwrap();
    let mut reading = empty.database().begin().await.unwrap();
    let grants: Vec<(String, String, String)> = sqlx::query_as(GRANTS)
        .fetch_all(reading.connection())
        .await
        .unwrap();
    drop(reading);
    empty.remove().await.unwrap();
    let granted: Vec<(String, String, String)> = GRANTED
        .iter()
        .map(|&(role, table, privilege)| (role.to_owned(), table.to_owned(), privilege.to_owned()))
        .collect();

    assert_eq!(grants, granted);
}

/// A row of every table of the board's is reached by either database role, of the tables that it reads, in its organisation's transactions alone: a transaction bound to another organisation, or to none, reaches none of it, and none writes a row of another organisation; but that the platform's, bound to none, reads every organisation's head and newest arrival's number.
///
/// Scenario: on an empty database of the board's shape, which keeps the head of `local` as the board's first migration made it, a row of `acme` is kept by hand in each of the board's tables, and `beta`'s head and its newest arrival's number; each database role counts the rows of each table that it reads, every table for the callers' and all but boards, receipts and links for the platform's, in a transaction bound to `acme`, in one bound to `beta` and in one bound to none; then each keeps a head of `acme` in a transaction bound to `beta`.
///
/// Expected behavior:
/// - bound to `acme`, each reads one row of each table that it reads, and `acme`'s head alone;
/// - bound to `beta`, each reads no row but `beta`'s head and its newest arrival's number;
/// - bound to none, the callers' reads no row, and the platform's no row but the three heads and the two newest arrivals' numbers;
/// - each keeping is refused by the row rule, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_row_is_reached_in_its_organisations_transactions_alone() {
    let empty = Empty::create().await.unwrap();
    empty.kept(ACME).await.unwrap();
    empty
        .kept("INSERT INTO head (org, seq) VALUES ('beta', 4); INSERT INTO arrivals (org, number) VALUES ('beta', 4)")
        .await
        .unwrap();
    let (acme, beta) = (organisation("acme"), organisation("beta"));
    let reads = |role: &str| -> &[&str] {
        if role == PLATFORM {
            &THE_PLATFORMS
        } else {
            &TABLES
        }
    };
    let mut seen = BTreeMap::new();
    let mut refused = Vec::new();

    for (role, taken) in ROLES {
        let database = empty.as_role(taken);
        let in_acme = bound_to(database.clone(), &acme).begin().await.unwrap();
        let in_beta = bound_to(database.clone(), &beta).begin().await.unwrap();
        let in_none = database.begin().await.unwrap();
        for (bound, unit) in [("acme", in_acme), ("beta", in_beta), ("none", in_none)] {
            seen.insert((role, bound), counted(unit, reads(role)).await);
        }
        let mut in_beta = bound_to(database, &beta).begin().await.unwrap();
        let kept = sqlx::query("INSERT INTO head (org, seq) VALUES ('acme', 9)")
            .execute(in_beta.connection())
            .await
            .unwrap_err();
        refused.push(code(&kept));
    }
    empty.remove().await.unwrap();

    let across = |role: &str, [arrivals, head]: [i64; 2]| -> Vec<i64> {
        reads(role)
            .iter()
            .map(|&table| match table {
                "arrivals" => arrivals,
                "head" => head,
                _ => 0,
            })
            .collect()
    };
    for role in [CALLERS, PLATFORM] {
        let every = vec![1; reads(role).len()];
        assert_eq!(
            seen[&(role, "acme")],
            (every, vec!["acme".to_owned()]),
            "{role}"
        );
        assert_eq!(
            seen[&(role, "beta")],
            (across(role, [1, 1]), vec!["beta".to_owned()]),
            "{role}"
        );
    }
    assert_eq!(seen[&(CALLERS, "none")], (across(CALLERS, [0, 0]), vec![]));
    assert_eq!(
        seen[&(PLATFORM, "none")],
        (
            across(PLATFORM, [2, 3]),
            vec!["acme".to_owned(), "beta".to_owned(), "local".to_owned()]
        )
    );
    assert_eq!(
        refused,
        [Some("42501".to_owned()), Some("42501".to_owned())]
    );
}

/// The callers' database role keeps a line of a kind of the board's own commands, or a grant's two, alone: a line of a kind that only the engine writes, or of a kind that the program does not know, is refused it by the row rule; the platform's keeps a line of every kind.
///
/// Scenario: for each kind that the program writes, and the kind `org.unknown`, each database role keeps a line of it that names no card, in a transaction of its own bound to `acme`.
///
/// Expected behavior:
/// - the callers' is refused, with the code of a right not held, `42501`, each kind that only the engine writes, `org.created`, which the migrations' role alone writes, and the kind that the program does not know, and keeps every other;
/// - the platform's keeps a line of every kind.
#[tokio::test]
async fn the_callers_keep_the_kinds_of_the_boards_own_commands_alone() {
    let empty = Empty::create().await.unwrap();
    let acme = organisation("acme");
    let kinds: Vec<&str> = Event::KINDS
        .iter()
        .map(|&(kind, _)| kind)
        .chain(["org.unknown"])
        .collect();
    let mut refused: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut seqs = 1_i64..;

    for (role, taken) in ROLES {
        let bound = bound_to(empty.as_role(taken), &acme);
        for (seq, kind) in seqs.by_ref().zip(&kinds) {
            let mut unit = bound.begin().await.unwrap();
            let kept = sqlx::query(
                "INSERT INTO events (org, seq, at, actor, via, kind, v, body, policy, prev, digest, salt)
                VALUES ('acme', $1, now(), '00000000-0000-0000-0000-000000000009', 'engine', $2, 1, '{}', 1,
                    CASE WHEN $1 > 1 THEN decode(repeat('00', 32), 'hex') END,
                    decode(repeat('00', 32), 'hex'), decode(repeat('00', 16), 'hex'))",
            )
            .bind(seq)
            .bind(*kind)
            .execute(unit.connection())
            .await;
            match kept {
                Ok(_) => unit.finish().await.unwrap(),
                Err(error) => {
                    assert_eq!(code(&error).as_deref(), Some("42501"), "{role} {kind}");
                    refused.entry(role).or_default().push(kind);
                }
            }
        }
    }
    empty.remove().await.unwrap();

    let not_theirs: Vec<&str> = THE_ENGINES
        .iter()
        .copied()
        .chain(["org.created", "org.unknown"])
        .collect();
    assert_eq!(refused.get(CALLERS), Some(&not_theirs));
    assert_eq!(refused.get(PLATFORM), None);
}

/// Each of the board's database roles is refused, as a right not held, what it is not granted: the platform's, a board's lock, a read of the boards, the receipts or the links, and a policy's keeping, a receipt's and a card's, which its calls never make; and either, the history of migrations, which the migrations' database role alone writes, and a card's deletion, which no call makes.
///
/// Scenario: on an empty database of the board's shape, the store of `test` as the platform's database role locks the board `main`; in transactions bound to `test`, the platform's reads the boards, the receipts and the links, and keeps a policy, a receipt and a card by hand; then each database role reads the history, and deletes the cards.
///
/// Expected behavior:
/// - the board's lock is `Corrupt`, with the code of a right not held, `42501`;
/// - each read and each keeping by hand, each read of the history and each deletion is refused with that code.
#[tokio::test]
async fn each_database_role_is_refused_what_it_is_not_granted() {
    let empty = Empty::create().await.unwrap();
    let test = organisation("test");
    let as_platform = empty.as_role(DatabaseRole::Platform);
    let store = PostgresStore::new(bound_to(as_platform.clone(), &test));
    let unit = store.begin().await.unwrap();
    let locked = store.lock_board(unit, &board("main")).await.err();
    let mut refusals = Vec::new();
    for statement in [
        "SELECT FROM boards",
        "SELECT FROM keys",
        "SELECT FROM links",
        "INSERT INTO policies (org, number, files) VALUES ('test', 1, '{}')",
        "INSERT INTO keys (org, actor, key, card, command, receipt, at)
        VALUES ('test', '00000000-0000-0000-0000-000000000009', 'k',
            '00000000-0000-0000-0000-000000000001', '{}', '{}', now())",
        "INSERT INTO cards (org, id, board, number, revision)
        VALUES ('test', '00000000-0000-0000-0000-000000000001', 'main', 1, 1)",
    ] {
        refusals.push(refusal(bound_to(as_platform.clone(), &test), statement.to_owned()).await);
    }
    for (_, taken) in ROLES {
        let database = empty.as_role(taken);
        for statement in [
            format!("SELECT FROM {HISTORY}"),
            "DELETE FROM cards".to_owned(),
        ] {
            refusals.push(refusal(bound_to(database.clone(), &test), statement).await);
        }
    }
    empty.remove().await.unwrap();

    let not_held = Failure::Corrupt("Postgres failed with `42501`.".to_owned());
    assert_eq!(locked, Some(not_held));
    assert_eq!(refusals, vec![Some("42501".to_owned()); 10]);
}

/// A run of the board's migrations that is not told both of its database roles' names is refused, with what to tell it, and keeps nothing, so that a later run told them grants to them.
///
/// Scenario: on an empty database made with the board's two database roles, the board's migrations are run under their history, told no name, as a run by hand is; then told only the callers'; then told both, after which the callers' database role reads the head of `test`.
///
/// Expected behavior:
/// - each of the first two runs is refused by the migration that grants, with the code of a raised exception, `P0001`, and the sentence that says what to tell it; it keeps no table and no history;
/// - the third runs, and the callers' database role reads no head.
#[tokio::test]
async fn a_run_not_told_both_names_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), &[]).await;
    let half = pg::migrate(
        empty.database(),
        HISTORY,
        sqlx::migrate!(),
        &TestDatabase::ROLES.told()[..1],
    )
    .await;
    let tables = empty.tables().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let as_callers = empty.as_role(DatabaseRole::Callers);
    let mut unit = bound_to(as_callers, &organisation("test"))
        .begin()
        .await
        .unwrap();
    let heads: Vec<i64> = sqlx::query_scalar("SELECT seq FROM head")
        .fetch_all(unit.connection())
        .await
        .unwrap();
    drop(unit);
    empty.remove().await.unwrap();

    let refused = Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The board's migrations put a row rule on its tables and grant them to the callers' database role and to the platform's, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the board's `migrate` sets from the database roles that it is given.".to_owned(),
    }));
    assert_eq!([untold, half], [refused.clone(), refused]);
    assert_eq!(tables, Vec::<String>::new());
    assert_eq!(heads, Vec::<i64>::new());
}

/// The manifest of the board's store, whose `told` the check of the queries' descriptions reads.
const MANIFEST: &str = include_str!("../../Cargo.toml");

/// The board's manifest declares, and its migrations read, the keys of its two database roles that `migrate` tells them, and no other: those of `pg`'s `DatabaseRoles::told`, their one home.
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

/// Returns how many rows of each of the board's tables `unit` reads, in their order, and the organisations of the heads that it reads, in order; the unit is then dropped.
async fn counted(mut unit: Transaction, tables: &[&str]) -> (Vec<i64>, Vec<String>) {
    let mut counts = Vec::with_capacity(tables.len());
    for table in tables {
        let count: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
            .fetch_one(unit.connection())
            .await
            .unwrap();
        counts.push(count);
    }
    let heads: Vec<String> = sqlx::query_scalar("SELECT org FROM head ORDER BY org")
        .fetch_all(unit.connection())
        .await
        .unwrap();
    (counts, heads)
}

/// Returns the code with which Postgres refuses `statement` in a transaction of `bound`, which is then dropped; none where it runs it. The inbox's tests take it too.
pub(crate) async fn refusal(bound: Bound, statement: String) -> Option<String> {
    let mut unit = bound.begin().await.unwrap();
    let ran = sqlx::query(AssertSqlSafe(statement))
        .execute(unit.connection())
        .await;
    ran.err().and_then(|error| code(&error))
}

/// Returns the code that Postgres gave `error`, where it gave one. The tests of the cell's side take it too.
pub(crate) fn code(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(sqlx::error::DatabaseError::code)
        .map(std::borrow::Cow::into_owned)
}
