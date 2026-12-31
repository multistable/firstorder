// SPDX-License-Identifier: Apache-2.0
//! What the board's migrations grant: each of its database roles what its calls need, and nothing else.

use firstorder_board_infrastructure::testing::Empty;
use pg::TestDatabase;

use super::{CALLERS, PLATFORM};

/// What the board's migrations grant to anyone but the tables' owner, each a database role, a table, or a column of one, and a privilege, in their order: what the store's calls that each database role is to make use, and nothing else.
const GRANTED: [(&str, &str, &str); 51] = [
    // `keep_arrivals`, which makes an organisation's row with its first arrival, locks it, and moves it on.
    (CALLERS, "arrivals", "INSERT"),
    (CALLERS, "arrivals", "SELECT"),
    (CALLERS, "arrivals", "UPDATE"),
    // The program's start, which reads whether the tables fit its migrations.
    (CALLERS, "board_migrations", "SELECT"),
    // `keep_policy`, which keeps a board that the policy names.
    (CALLERS, "boards", "INSERT"),
    // `lock_board`, which locks the row, `keep_policy`, which finds a board kept already, and `append`, whose move of the next number reads it.
    (CALLERS, "boards", "SELECT"),
    // `lock_board`, which locks the row, and `append`, which moves its next number on.
    (CALLERS, "boards", "UPDATE"),
    // `append`, which keeps a card that a line creates.
    (CALLERS, "cards", "INSERT"),
    // `lock`, `read_card`, `read_numbered`, `listed`, `asks`, `facts`, which counts a board's cards, and `append`, which reads a card's revision.
    (CALLERS, "cards", "SELECT"),
    // `lock`, which locks the row, and `append`, which moves its revision on and writes what a list tells of the card.
    (CALLERS, "cards", "UPDATE"),
    // `append`, of the kinds of the board's own commands, a grant's two, the two of a member's binding, the two of an organisation's pause and a policy's change, alone.
    (CALLERS, "events", "INSERT"),
    // `lock`, `lines`, `facts`, `read_card`, `asks`, `follow`, `page`, and `append`, which reads the digest of the line before its own.
    (CALLERS, "events", "SELECT"),
    // `append`, which makes an organisation's head with its first line.
    (CALLERS, "head", "INSERT"),
    // `append`, `follow` and `asks`.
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
    // `keep_object`, of an object of which nothing is kept.
    (CALLERS, "objects", "INSERT"),
    // `policy_and_object`, `policy_and_objects`, and `keep_object`, which finds the row that it writes again.
    (CALLERS, "objects", "SELECT"),
    // `keep_object`, of an object of which something is kept.
    (CALLERS, "objects", "UPDATE"),
    // `keep_policy`.
    (CALLERS, "policies", "INSERT"),
    // `policy`, `policy_and_object` and `policy_and_objects`, as a request reads the policy in force, and `keep_policy`, which numbers the next.
    (CALLERS, "policies", "SELECT"),
    // The cell's side's `newest_arrivals`.
    (PLATFORM, "arrivals", "SELECT"),
    // The program's start, which reads whether the tables fit its migrations.
    (PLATFORM, "board_migrations", "SELECT"),
    // `lock`, which locks a card's row, and `append`, which reads its revision and names its board in each line.
    (PLATFORM, "cards", "SELECT"),
    // `lock`, which locks a card's row, and `append`, which moves its revision on and writes what a list tells of the card.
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
    // `linked`, which finds the cards of an address: of a link, its card and its target, and not its id.
    (PLATFORM, "links.card", "SELECT"),
    (PLATFORM, "links.form", "SELECT"),
    (PLATFORM, "links.locator", "SELECT"),
    (PLATFORM, "links.org", "SELECT"),
    // `policy`, as the engine reads the policy in force.
    (PLATFORM, "policies", "SELECT"),
];

/// The board's migrations grant each of its database roles what its store calls need, and nothing else: no other privilege, no other table and no other column, and nothing to any other role or to every role.
///
/// Scenario: on an empty database of the board's shape, every grant on a table of its schema, or on a column, to anyone but the table's owner is read from the catalogue.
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
