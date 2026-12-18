// SPDX-License-Identifier: Apache-2.0
//! No fault: the doc comment is one block.

/**
 * One is one.
 *
 * Scenario: one is read from its text.
 *
 * Expected behavior:
 * - it is.
 */
#[test]
fn one_is_one() {
    assert_eq!("1".parse(), Ok(1));
}
