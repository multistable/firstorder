// SPDX-License-Identifier: Apache-2.0
//! The unit that the store on Postgres begins on a card, held to its port's clause.

use board_ports::suite;
use firstorder_board_infrastructure::testing::Empty;

/// A unit that is begun on a card reads the card with its lines, and goes on at that moment.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_begun_on_a_card_reads_it_and_its_lines_at_one_moment() {
    let empty = Empty::create().await.unwrap();
    suite::a_unit_begun_on_a_card_reads_it_and_its_lines_at_one_moment(&empty).await;
    empty.remove().await.unwrap();
}
