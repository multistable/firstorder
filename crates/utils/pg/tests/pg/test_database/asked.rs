// SPDX-License-Identifier: Apache-2.0
//! What a test database reads for the tests of every store: every grant.

use std::time::Duration;

use firstorder_pg::TestDatabase;

use crate::fresh_with;

/// The role that this file's test grants to: one that owns nothing.
const BOUND: &str = "firstorder_test_bound";

/// Every grant to anyone but its owner is read, on a table, a sequence or a column, to a role or to every role, and none of the owner's own, nor any of another schema's.
///
/// Scenario: on an empty database, the migrations' database role makes the table `marks` and the sequence `numbers`, and in the schema `aside` a second table `marks`. It grants the reading of the first table to the role `firstorder_test_bound` and to every role; the update of its column `n` to that role, the insert of it to every role, and a reference to it to itself, the owner; the use of the sequence to that role; and the reading of the second table and the update of its column `n` to that role. The grants are then read.
///
/// Expected behavior:
/// - the grants are five, in order, each with its grantee, its place and its privilege: every role's two, of the table and of the column, and that role's three, of the table, of the column and of the sequence;
/// - none is the owner's, and none is of the schema `aside`.
#[tokio::test]
async fn every_grant_to_anyone_but_its_owner_is_read_with_its_place_and_its_privilege() {
    let test = fresh_with(Duration::from_secs(1), Duration::from_secs(10), &[BOUND])
        .await
        .unwrap();
    test.kept(
        "CREATE TABLE marks (n integer);
        CREATE SEQUENCE numbers;
        CREATE SCHEMA aside;
        CREATE TABLE aside.marks (n integer);
        GRANT SELECT ON marks TO firstorder_test_bound, PUBLIC;
        GRANT UPDATE (n) ON marks TO firstorder_test_bound;
        GRANT INSERT (n) ON marks TO PUBLIC;
        GRANT REFERENCES (n) ON marks TO firstorder_test_owner;
        GRANT USAGE ON SEQUENCE numbers TO firstorder_test_bound;
        GRANT SELECT, UPDATE (n) ON aside.marks TO firstorder_test_bound",
    )
    .await
    .unwrap();

    let grants = TestDatabase::grants(test.database()).await.unwrap();
    test.remove().await.unwrap();

    let expected = [
        ("PUBLIC", "marks", "SELECT"),
        ("PUBLIC", "marks.n", "INSERT"),
        (BOUND, "marks", "SELECT"),
        (BOUND, "marks.n", "UPDATE"),
        (BOUND, "numbers", "USAGE"),
    ]
    .map(|(grantee, place, privilege)| {
        (grantee.to_owned(), place.to_owned(), privilege.to_owned())
    });
    assert_eq!(grants, expected);
}
