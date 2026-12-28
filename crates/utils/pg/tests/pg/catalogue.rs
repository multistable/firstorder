// SPDX-License-Identifier: Apache-2.0
//! The catalogue check: what lets a role that a row rule is to bind pass it by, and what lets a row of one key reach a transaction of another through the database's own tables, views and functions.

use firstorder_pg::{Bound, Flaw, Gap, Key, TestDatabase, catalogue, keyed};
use sqlx::AssertSqlSafe;
use uuid::Uuid;

/// The role that the tests name, which a row rule is to bind.
const BOUND: &str = "firstorder_test_bound";

/// The row rule over the column `org`, as a context's migration writes it.
macro_rules! rule {
    () => {
        "org = nullif(current_setting('firstorder.key', true), '')"
    };
}

/// The form of a read bound to none, over the setting of a bound transaction, as a context's migration writes it.
macro_rules! none {
    () => {
        "nullif(current_setting('firstorder.key', true), '') IS NULL"
    };
}

mod across;
mod calls;
mod compared;
mod depends;
mod sets;

/// A role that the test database makes for a name passes no rule by, on a database whose tables the migrations' database role owns.
///
/// Scenario: on an empty database, a named role is made, and the migrations' database role makes a table; the catalogue is read for that role.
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

/// Each way that a role passes a rule by is a flaw: a member of the migrations' database role, a role that owns a table, one that may bypass every rule, a superuser, and a role that the server does not hold.
///
/// Scenario: on an empty database, where the migrations' database role makes the table `marks` and the superuser the table `theirs`, the superuser plants five roles: a member of the migrations' database role, the owner of `theirs`, one that bypasses every rule, a superuser, and one that it then drops. The catalogue is read for the first two, then the next two, then the last and a role that the test database made for a name.
///
/// Expected behavior:
/// - the member is a member of the migrations' database role, which owns `marks`, and the owner owns `theirs`;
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

/// A database whose tables each carry the key first in every unique index, exclusion constraint and foreign key, under the row rule, with views and functions that run with their caller's rights, has no gap: a restrictive policy, a partial unique index, an exclusion constraint that compares the key by equality, a view's own definition, Postgres's own triggers of a foreign key and a table named as carrying no key among them.
///
/// Scenario: on an empty database, the migrations' database role makes a domain over `text`, as access's organisation's id is one; the list `list`, keyed by the domain and named as carrying no key; `marks`, whose key `org` is of the domain, first in its primary key and in its foreign key to `list`; `notes`, whose `org` is `text`, first in its unique key, its partial unique index, its exclusion constraint, by equality, and its foreign key to `marks`; the row rule on both, with its check on `marks` and none on `notes`, and a restrictive policy on `notes`; a view of `notes` that runs with its caller's rights and a function that runs with them. The catalogue is read for the key `org`, `list` named.
///
/// Expected behavior:
/// - it finds no gap.
#[tokio::test]
async fn a_database_whose_tables_keep_each_key_apart_has_no_gap() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    test.kept(concat!(
        "CREATE DOMAIN tenant AS text COLLATE \"C\";
        CREATE TABLE list (id tenant PRIMARY KEY);
        CREATE TABLE marks (
            org tenant NOT NULL REFERENCES list (id), n integer, PRIMARY KEY (org, n));
        CREATE TABLE notes (
            org text NOT NULL, n integer, body text, UNIQUE (org, body),
            FOREIGN KEY (org, n) REFERENCES marks (org, n));
        CREATE UNIQUE INDEX notes_one ON notes (org) WHERE body IS NULL;
        ALTER TABLE notes ADD CONSTRAINT notes_apart EXCLUDE USING btree (org WITH =, n WITH =);
        ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
        ALTER TABLE notes ENABLE ROW LEVEL SECURITY;
        CREATE POLICY one_organisation ON marks USING (",
        rule!(),
        ") WITH CHECK (",
        rule!(),
        ");
        CREATE POLICY one_organisation ON notes USING (",
        rule!(),
        ");
        CREATE POLICY quiet ON notes AS RESTRICTIVE FOR SELECT USING (n > 0);
        CREATE VIEW noted WITH (security_invoker = true) AS SELECT org, n FROM notes;
        CREATE FUNCTION counted() RETURNS bigint LANGUAGE sql AS 'SELECT count(*) FROM notes';"
    ))
    .await
    .unwrap();

    let gaps = keyed(test.database(), "org", &["list"]).await;
    test.remove().await.unwrap();

    assert_eq!(gaps, Ok(vec![]));
}

/// What [`each_way_that_a_row_reaches_another_key_is_a_gap`] plants as the migrations' database role, as its scenario says.
const PLANTED: &str = concat!(
    "CREATE EXTENSION btree_gist;
    CREATE TABLE loose (n integer);
    CREATE TABLE list (n integer);
    CREATE SCHEMA other;
    CREATE TABLE other.list (n integer);
    CREATE TABLE bare (org text NOT NULL);
    CREATE TABLE checked (org text NOT NULL);
    ALTER TABLE checked ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON checked USING (",
    rule!(),
    ") WITH CHECK (true);
    CREATE TABLE idle (org text NOT NULL);
    CREATE POLICY one_organisation ON idle USING (",
    rule!(),
    ");
    CREATE TABLE open (org text NOT NULL);
    ALTER TABLE open ENABLE ROW LEVEL SECURITY;
    CREATE POLICY everything ON open USING (true);
    CREATE TABLE pair (org text NOT NULL, t text NOT NULL, PRIMARY KEY (org, t));
    ALTER TABLE pair ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON pair USING (",
    rule!(),
    ");
    CREATE POLICY more ON pair FOR SELECT USING (t <> '');
    CREATE POLICY written ON pair FOR INSERT WITH CHECK (true);
    CREATE TABLE led (org text NOT NULL, t text NOT NULL, UNIQUE (t));
    ALTER TABLE led ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON led USING (",
    rule!(),
    ");
    CREATE UNIQUE INDEX led_second ON led (t, org);
    ALTER TABLE led ADD CONSTRAINT led_apart EXCLUDE USING btree (t WITH =);
    ALTER TABLE led ADD CONSTRAINT led_unequal EXCLUDE USING gist (org WITH <>, t WITH =);
    ALTER TABLE led ADD CONSTRAINT led_after FOREIGN KEY (t, org) REFERENCES pair (org, t);
    ALTER TABLE led ADD CONSTRAINT led_crossed FOREIGN KEY (org, t) REFERENCES pair (t, org);
    CREATE RULE copied AS ON INSERT TO pair
        DO ALSO INSERT INTO led (org, t) SELECT NEW.org, p.t FROM pair p;
    CREATE FUNCTION noted() RETURNS trigger LANGUAGE plpgsql AS $$BEGIN RETURN OLD; END$$;
    CREATE TRIGGER noting BEFORE DELETE ON pair FOR EACH ROW EXECUTE FUNCTION noted();
    CREATE VIEW seen AS SELECT org FROM pair;
    CREATE VIEW other.seen AS SELECT org FROM pair;
    CREATE MATERIALIZED VIEW kept AS SELECT org FROM pair;
    CREATE FUNCTION owned(integer) RETURNS integer LANGUAGE sql SECURITY DEFINER AS 'SELECT 1';"
);

/// Each way that a row of one key reaches a transaction of another through the database's own objects is a gap: a table with no key, a foreign table among them, a table of another schema with the name of one named as carrying none, a keyed table with no row rule, a policy that lets every row through or widens the rule by its expression or its check, a unique index, an exclusion constraint or a foreign key that does not start with the key or crosses it, an exclusion constraint that compares the key by another operator than equality, and one that does so by an extension's operator class, a rewrite rule, a trigger, a view that reads as its owner, and a function that runs as it.
///
/// Scenario: on an empty database, the migrations' database role adds the extension `btree_gist` and makes `loose`, with no column `org`, not named; `list`, with none, named, and `other.list`, with none, in the schema `other`; `bare`, keyed, with no row rule; `checked`, keyed, whose one policy holds the row rule's expression and lets every row be written; `idle`, keyed, with the row rule's policy and the rule not enabled; `open`, keyed, whose row rule is enabled with a policy that lets every row through; `pair`, keyed first in its primary key, under the row rule, a second permissive policy for reads and a third for inserts that lets every row be written, with a rewrite rule that copies its rows into `led` on an insert, and a trigger before a deletion; `led`, keyed and under the row rule, with a unique key on its column `t` alone, a unique index on `t` then `org`, an exclusion constraint on `t` alone, one on `org` by `<>` then `t`, a foreign key by `t` then `org` to `pair`'s `org` then `t`, so that it starts with another column than the key and references the key first, and one by `org` then `t` to `pair`'s `t` then `org`, so that it starts with the key and references another column first; a view of `pair`, one of the same name in `other` and a materialized view of it, none with its caller's rights; and a function that takes an integer and runs with its owner's rights. The superuser then makes a foreign table, keyed. The catalogue is read for the key `org`, `list` named.
///
/// Expected behavior:
/// - `loose` and `other.list` are unkeyed; `afar`, the foreign table, `bare`, `checked`, `idle` and `open` are unruled;
/// - `checked`'s policy, `open`'s, and `pair`'s second and third widen the rule;
/// - the exclusion constraint on `org` by `<>` holds the key by an operator class of `btree_gist`;
/// - each of `led`'s two foreign keys, its two exclusion constraints, its unique index and its unique key does not start with the key, or compares it by another operator than equality;
/// - `pair`'s rewrite rule and its trigger are gaps;
/// - the materialized view and the two views read as their owner, the one of `other` by its schema, and the function runs as it.
#[tokio::test]
async fn each_way_that_a_row_reaches_another_key_is_a_gap() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    test.kept(PLANTED).await.unwrap();
    run(
        &test,
        "CREATE FOREIGN DATA WRAPPER nowhere;
        CREATE SERVER yonder FOREIGN DATA WRAPPER nowhere;
        CREATE FOREIGN TABLE afar (org text NOT NULL) SERVER yonder;"
            .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &["list"]).await;
    test.remove().await.unwrap();

    assert_eq!(gaps, Ok(planted_gaps()));
}

/// Returns the gaps of what [`each_way_that_a_row_reaches_another_key_is_a_gap`] plants, in the order that [`keyed`] gives them.
fn planted_gaps() -> Vec<Gap> {
    let named = |table: &str, name: &str| (table.to_owned(), name.to_owned());
    let not_first = |(table, name)| Gap::KeyNotFirst { table, name };
    let widened = |(table, policy)| Gap::Widened { table, policy };
    let mut gaps: Vec<Gap> = ["loose", "other.list"]
        .map(|table| Gap::Unkeyed {
            table: table.to_owned(),
        })
        .into();
    gaps.extend(
        ["afar", "bare", "checked", "idle", "open"].map(|table| Gap::Unruled {
            table: table.to_owned(),
        }),
    );
    gaps.extend(
        [
            named("checked", "one_organisation"),
            named("open", "everything"),
            named("pair", "more"),
            named("pair", "written"),
        ]
        .map(widened),
    );
    gaps.push(Gap::ComparedBy {
        table: "led".to_owned(),
        name: "led_unequal".to_owned(),
        class: "operator class public.gist_text_ops for access method gist".to_owned(),
    });
    gaps.extend(
        [
            named("led", "led_after"),
            named("led", "led_apart"),
            named("led", "led_crossed"),
            named("led", "led_second"),
            named("led", "led_t_key"),
            named("led", "led_unequal"),
        ]
        .map(not_first),
    );
    gaps.extend([
        Gap::Rewritten {
            table: "pair".to_owned(),
            name: "copied".to_owned(),
        },
        Gap::Triggered {
            table: "pair".to_owned(),
            name: "noting".to_owned(),
        },
    ]);
    gaps.extend(["kept", "other.seen", "seen"].map(|view| Gap::ViewAsOwner {
        view: view.to_owned(),
    }));
    gaps.push(Gap::FunctionAsOwner {
        function: "owned(integer)".to_owned(),
    });
    gaps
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

/// Returns what each of `queries` answers, in their order, as [`BOUND`] reads them in one transaction bound to `alpha`.
async fn read<const N: usize>(test: &TestDatabase, queries: [&'static str; N]) -> Vec<Vec<String>> {
    let served = test.as_role(BOUND).unwrap();
    let mut reading = Bound::new(served, Key::read("alpha").unwrap())
        .begin()
        .await
        .unwrap();
    let mut answers = Vec::new();
    for query in queries {
        let answer = sqlx::query_scalar(query)
            .fetch_all(reading.connection())
            .await
            .unwrap();
        answers.push(answer);
    }
    reading.finish().await.unwrap();
    answers
}
