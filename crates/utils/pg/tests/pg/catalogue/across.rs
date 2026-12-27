// SPDX-License-Identifier: Apache-2.0
//! A read across keys that a caller names: the one policy that it lets through, what that policy lets a role read, and each wider policy, one over a function that shadows Postgres's among them, each member of its role and each column that it names.

use std::num::NonZeroU32;

use firstorder_pg::{Across, Bound, Database, Gap, Key, TestDatabase, keyed, keyed_across};
use uuid::Uuid;

use super::{BOUND, run};

/// A second role that the tests name, for whom no read is named.
const OTHER: &str = "firstorder_test_other";

/// What [`a_named_read_across_keys_is_no_gap_and_reads_every_key_bound_to_none_alone`] plants as the migrations' database role: the table `looked`, whose key `org` is first in its primary key, with a number, a `uuid`, a time, a date and a domain over a number, under the row rule, and a policy by which [`BOUND`] alone reads every row for `SELECT` alone where none is bound; two rows of the keys `alpha` and `beta`; and the grant of every row to [`BOUND`].
const LOOKED: &str = concat!(
    "CREATE DOMAIN tally AS bigint;
    CREATE TABLE looked (
        org text NOT NULL PRIMARY KEY, seq bigint NOT NULL, card uuid, due timestamptz,
        day date, n tally);
    ALTER TABLE looked ENABLE ROW LEVEL SECURITY;
    CREATE POLICY one_organisation ON looked USING (",
    rule!(),
    ") WITH CHECK (",
    rule!(),
    ");
    CREATE POLICY the_role_looks ON looked FOR SELECT TO firstorder_test_bound USING (",
    none!(),
    ");
    INSERT INTO looked (org, seq) VALUES ('alpha', 1), ('beta', 2);
    GRANT SELECT ON looked TO firstorder_test_bound;"
);

/// A read across keys that is named is no gap, and lets its role read every key's rows in a transaction bound to none, and its own key's alone in a bound one; read with no read named, the same policy widens the row rule.
///
/// Scenario: on an empty database made with [`BOUND`], the migrations' database role plants [`LOOKED`]. The catalogue is read for the key `org` with the read of `looked` for [`BOUND`] named, and again with none named; Postgres's writing of the policy's expression is read; then, as [`BOUND`], `looked`'s keys are read in a transaction bound to none, and in one bound to `alpha`.
///
/// Expected behavior:
/// - with the read named, it finds no gap; with none, the policy widens the rule;
/// - Postgres writes the expression back as the check reads it;
/// - bound to none the role reads both keys, and bound to `alpha` that key's alone.
#[tokio::test]
async fn a_named_read_across_keys_is_no_gap_and_reads_every_key_bound_to_none_alone() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[BOUND])
        .await
        .unwrap();
    test.kept(LOOKED).await.unwrap();
    let read = Across {
        tables: &["looked"],
        role: BOUND,
    };

    let named = keyed_across(test.database(), "org", &[], read).await;
    let unnamed = keyed(test.database(), "org", &[]).await;
    let written = written(&test, "the_role_looks").await;
    let served = test.as_role(BOUND).unwrap();
    let unbound = keys(&served, None).await;
    let alpha = keys(&served, Some(Key::read("alpha").unwrap())).await;
    test.remove().await.unwrap();

    assert_eq!(named, Ok(vec![]));
    assert_eq!(
        unnamed,
        Ok(vec![Gap::Widened {
            table: "looked".to_owned(),
            policy: "the_role_looks".to_owned()
        }])
    );
    assert_eq!(
        written,
        "(NULLIF(current_setting('firstorder.key'::text, true), ''::text) IS NULL)"
    );
    assert_eq!(unbound, ["alpha", "beta"]);
    assert_eq!(alpha, ["alpha"]);
}

/// Returns what [`each_wider_read_across_keys_and_each_column_that_carries_more_is_a_gap`] plants as the tests' superuser, as its scenario says, for the read's role `reader` and its members `inherits`, `sets` and `through`, on the test database `name`: the roles and their grants, then, as the migrations' database role, every other statement.
fn wider(name: &str, [reader, inherits, sets, through]: [&str; 4]) -> String {
    let none = none!();
    let rule = rule!();
    format!(
        "CREATE ROLE {reader};
        CREATE ROLE {inherits};
        GRANT {reader} TO {inherits} WITH INHERIT TRUE, SET FALSE;
        CREATE ROLE {sets};
        GRANT {reader} TO {sets} WITH INHERIT FALSE, SET TRUE;
        CREATE ROLE {through};
        GRANT {inherits} TO {through};
        SET LOCAL ROLE firstorder_test_owner;
        ALTER DATABASE {name} SET search_path = public, pg_catalog;
        CREATE TYPE public.uuid AS (t text);
        CREATE DOMAIN forged AS public.uuid;
        CREATE DOMAIN word AS text;
        CREATE DOMAIN words AS word;
        CREATE DOMAIN tally AS bigint;
        CREATE DOMAIN tallied AS tally;
        CREATE TYPE note AS (t text);
        CREATE TYPE mood AS ENUM ('calm');
        CREATE TABLE looked (
            org text NOT NULL PRIMARY KEY, seq bigint NOT NULL, body text, doc jsonb,
            blob bytea, said word, card public.uuid, held forged, label varchar(20),
            seqs bigint[], pair note, deep words, mood mood, raw json, span int8range,
            tallies tally[], tall tallied);
        ALTER TABLE looked ENABLE ROW LEVEL SECURITY;
        CREATE POLICY one_organisation ON looked USING ({rule});
        CREATE POLICY every_command ON looked TO {reader} USING ({none});
        CREATE POLICY for_update ON looked FOR UPDATE TO {reader} USING ({none});
        CREATE POLICY another_role ON looked FOR SELECT TO {OTHER} USING ({none});
        CREATE POLICY every_role ON looked FOR SELECT USING ({none});
        CREATE POLICY two_roles ON looked FOR SELECT TO {reader}, {OTHER} USING ({none});
        CREATE POLICY another_setting ON looked FOR SELECT TO {reader}
            USING (nullif(current_setting('firstorder.other', true), '') IS NULL);
        CREATE POLICY or_more ON looked FOR SELECT TO {reader} USING ({none} OR seq > 0);
        CREATE POLICY everything ON looked FOR SELECT TO {reader} USING (true);
        CREATE FUNCTION public.current_setting(text, boolean) RETURNS text
            LANGUAGE sql AS 'SELECT NULL::text';
        CREATE FUNCTION public.set_config(text, text, boolean) RETURNS text
            LANGUAGE sql AS 'SELECT NULL::text';
        CREATE POLICY shadowed ON looked FOR SELECT TO {reader}
            USING (nullif(public.current_setting('firstorder.key', true), '') IS NULL);
        CREATE TABLE unnamed (org text NOT NULL PRIMARY KEY, seq bigint NOT NULL);
        ALTER TABLE unnamed ENABLE ROW LEVEL SECURITY;
        CREATE POLICY one_organisation ON unnamed USING ({rule});
        CREATE POLICY the_role_looks ON unnamed FOR SELECT TO {reader} USING ({none});
        CREATE TABLE shadowed (org text NOT NULL PRIMARY KEY);
        ALTER TABLE shadowed ENABLE ROW LEVEL SECURITY;
        CREATE POLICY one_organisation ON shadowed
            USING (org = nullif(public.current_setting('firstorder.key', true), ''));"
    )
}

/// Each policy wider than a named read across keys is a gap: for every command, for another command, for another role, for every role, for that role and another, over another setting, over that form or more, letting every row through, over a `current_setting` of another schema that the search path puts first, beside a `set_config` of that schema, or on a table that is not named; a row rule over that function holds no row rule, and each policy over it depends on it; each role but a superuser that is a member of the read's role, as it inherits that role's rights, as it may only set its role to it, or as a member of such a member, is a gap; and on a named table each column, other than the key, of a type that is none of Postgres's own allowed ones is a gap, a type that takes the name `uuid` in another schema that the search path puts first among them.
///
/// Scenario: on an empty database made with [`OTHER`], the superuser plants the read's role and three of its members: one that inherits its rights and may not set its role to it, one that may set its role to it and inherits nothing, and a member of the first. Then, as the migrations' database role, it sets the database's search path to `public` before `pg_catalog`; makes in `public` a type `uuid` over `text`, and domains over it, over `text`, over that domain, over `bigint` and over that one, a type over `text` and an enum; and makes the table `looked`, keyed first in its primary key, with a number and fifteen columns: a `text`, a `jsonb`, a `bytea`, the domain over `text`, the `uuid` of `public`, the domain over it, a `varchar`, an array of `bigint`, the type over `text`, the domain over the domain over `text`, the enum, a `json`, a range of `bigint`, an array of the domain over `bigint` and the domain over that domain; under the row rule, with eight policies: one for every command for the read's role where none is bound, one for `UPDATE` for it so, one for `SELECT` for [`OTHER`] so, one for every role so, one for both roles so, one for the read's role where none is bound in another setting, one for it where none is bound or the number is above zero, one for it that lets every row through, and, once a function `current_setting` of `public` that takes what Postgres's takes is made, and a function `set_config` of `public` that does too, both answering none, one for it where none is bound by that function; the table `unnamed`, keyed, under the row rule, with the one policy that a named read holds; and the table `shadowed`, keyed, whose one policy is the row rule's over that function. On a new database handle of one connection, which takes the search path, the catalogue is read for the key `org` with the read of `looked` alone for the read's role named; then the search path is read on that connection. The planted roles are dropped with the tables.
///
/// Expected behavior:
/// - `shadowed` holds no row rule;
/// - each of `looked`'s nine policies widens the rule, and so do `shadowed`'s and `unnamed`'s;
/// - the policy `shadowed` of `looked` and the one of `shadowed` each depend on the `current_setting` of `public`;
/// - each of the three members reads as the read's role;
/// - each of `looked`'s fifteen columns carries more than a number, and its number carries nothing;
/// - the `set_config` of `public` takes nothing of the check, and its search path ends with its transaction: the connection's is the database's again.
#[tokio::test]
async fn each_wider_read_across_keys_and_each_column_that_carries_more_is_a_gap() {
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[OTHER])
        .await
        .unwrap();
    let planted = format!("firstorder_planted_{}", Uuid::new_v4().simple());
    let roles = ["reader", "inherits", "sets", "through"].map(|role| format!("{planted}_{role}"));
    let [reader, inherits, sets, through] = roles.each_ref().map(String::as_str);
    run(&test, wider(test.name(), [reader, inherits, sets, through])).await;
    let read = Across {
        tables: &["looked"],
        role: reader,
    };

    let anew = test
        .connected(NonZeroU32::MIN, TestDatabase::TIMEOUTS)
        .await
        .unwrap();
    let gaps = keyed_across(&anew, "org", &[], read).await;
    let mut after = anew.begin().await.unwrap();
    let path: String = sqlx::query_scalar("SHOW search_path")
        .fetch_one(after.connection())
        .await
        .unwrap();
    after.finish().await.unwrap();
    run(
        &test,
        format!(
            "DROP TABLE looked, unnamed, shadowed; DROP ROLE {through}, {inherits}, {sets}, {reader};"
        ),
    )
    .await;
    test.remove().await.unwrap();

    let widened = |table: &str, policy: &str| Gap::Widened {
        table: table.to_owned(),
        policy: policy.to_owned(),
    };
    let member = |role: &str| Gap::Member {
        role: role.to_owned(),
    };
    let carries = |column: &str| Gap::Carries {
        table: "looked".to_owned(),
        column: column.to_owned(),
    };
    let mut expected = vec![Gap::Unruled {
        table: "shadowed".to_owned(),
    }];
    expected.extend(
        [
            "another_role",
            "another_setting",
            "every_command",
            "every_role",
            "everything",
            "for_update",
            "or_more",
            "shadowed",
            "two_roles",
        ]
        .map(|policy| widened("looked", policy)),
    );
    expected.push(widened("shadowed", "one_organisation"));
    expected.push(widened("unnamed", "the_role_looks"));
    expected.extend(
        [("looked", "shadowed"), ("shadowed", "one_organisation")].map(|(table, policy)| {
            Gap::Depends {
                table: table.to_owned(),
                policy: policy.to_owned(),
                on: "function public.current_setting(text,boolean)".to_owned(),
            }
        }),
    );
    expected.extend([inherits, sets, through].map(member));
    expected.extend(
        [
            "blob", "body", "card", "deep", "doc", "held", "label", "mood", "pair", "raw", "said",
            "seqs", "span", "tall", "tallies",
        ]
        .map(carries),
    );
    assert_eq!(gaps, Ok(expected));
    assert_eq!(path, "public, pg_catalog");
}

/// Returns the expression of `looked`'s policy `policy`, as Postgres writes it back.
async fn written(test: &TestDatabase, policy: &str) -> String {
    let mut reading = test.database().begin().await.unwrap();
    let written = sqlx::query_scalar(
        "SELECT pg_get_expr(polqual, polrelid) FROM pg_policy
        WHERE polrelid = 'looked'::regclass AND polname = $1",
    )
    .bind(policy)
    .fetch_one(reading.connection())
    .await
    .unwrap();
    reading.finish().await.unwrap();
    written
}

/// Returns the keys of `looked`'s rows, in order, as a transaction of `served` reads them, bound to `key` where one is given, and to none where none is.
async fn keys(served: &Database, key: Option<Key>) -> Vec<String> {
    let mut reading = match key {
        Some(key) => Bound::new(served.clone(), key).begin().await.unwrap(),
        None => served.begin().await.unwrap(),
    };
    let keys = sqlx::query_scalar("SELECT org FROM looked ORDER BY org")
        .fetch_all(reading.connection())
        .await
        .unwrap();
    reading.finish().await.unwrap();
    keys
}
