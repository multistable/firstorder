// SPDX-License-Identifier: Apache-2.0
//! A planted test, which only a check of every target reads.

/// The number is the one.
///
/// Scenario: it is made.
///
/// Expected behavior:
/// - it is 1.
#[test]
fn the_number_is_one() {
    assert_eq!(number(), 1);
}

/// The number is the one, by a test that stops first.
///
/// Scenario: it is made.
///
/// Expected behavior:
/// - it is 1.
#[test]
fn the_number_is_one_later() {
    // The fault of todo: the test ends here.
    todo!();
    // The fault of unreachable_code: the assertion is never reached.
    assert_eq!(number(), 1);
}

/// Returns the number.
fn number() -> u32 {
    // The fault of needless_return: the last line is what a function returns.
    return 1;
}
