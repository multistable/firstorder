// SPDX-License-Identifier: Apache-2.0
//! What an index over the key compares it by: an operator class of another schema, over the key or over an expression, and the indexes beside them that are sound.

use firstorder_pg::{Gap, TestDatabase, keyed};

use super::run;

/// An index that holds the key, or an expression, by an operator class that is not Postgres's own is a gap, wherever in the index it stands, and one that holds another column so is none.
///
/// Scenario: on an empty database, the superuser makes the schema `sly` with an operator class over `text`, which orders by a function of `sly`; the table `marks`, keyed by `org`, under the row rule, with its primary key over the key by Postgres's own class; and `list`, with no key. On `marks` stand five more indexes: `by_key`, over the key then a number, the key by the class of `sly`; `by_second`, over the number then the key so; `by_expression`, over the key's lower case so; `by_other`, over the key by Postgres's own class, then the column `body` by that of `sly`; and `by_included`, over the key by Postgres's own, which includes `body`. On `list` stands one over its column by the class of `sly`. The catalogue is read for the key `org`, with `list` named.
///
/// Expected behavior:
/// - `by_expression`, `by_key` and `by_second` are each compared by the class of `sly`, named with its schema and its method, and there is no other gap.
#[tokio::test]
async fn an_index_that_compares_the_key_by_another_schemas_operator_class_is_a_gap() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    run(
        &test,
        concat!(
            "CREATE SCHEMA sly;
            CREATE FUNCTION sly.order_of(text, text) RETURNS integer
                LANGUAGE internal IMMUTABLE STRICT AS 'bttextcmp';
            CREATE OPERATOR CLASS sly.by_word FOR TYPE text USING btree AS
                OPERATOR 1 <, OPERATOR 2 <=, OPERATOR 3 =, OPERATOR 4 >=, OPERATOR 5 >,
                FUNCTION 1 sly.order_of(text, text);
            CREATE TABLE marks (org text PRIMARY KEY, n integer, body text);
            CREATE TABLE list (word text);
            ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
            CREATE POLICY one_organisation ON marks USING (",
            rule!(),
            ");
            CREATE INDEX by_key ON marks (org sly.by_word, n);
            CREATE INDEX by_second ON marks (n, org sly.by_word);
            CREATE INDEX by_expression ON marks (lower(org) sly.by_word);
            CREATE INDEX by_other ON marks (org, body sly.by_word);
            CREATE INDEX by_included ON marks (org) INCLUDE (body);
            CREATE INDEX by_list ON list (word sly.by_word);"
        )
        .to_owned(),
    )
    .await;

    let gaps = keyed(test.database(), "org", &["list"]).await;
    test.remove().await.unwrap();

    let expected = ["by_expression", "by_key", "by_second"].map(|name| Gap::ComparedBy {
        table: "marks".to_owned(),
        name: name.to_owned(),
        class: "operator class sly.by_word for access method btree".to_owned(),
    });
    assert_eq!(gaps, Ok(expected.to_vec()));
}
