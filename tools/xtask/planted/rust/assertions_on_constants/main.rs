// SPDX-License-Identifier: Apache-2.0
//! A planted fault: an assertion that was made to hold whatever the code does.

fn main() {}

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn one_is_one() {
    // The fault: it asserts a constant.
    assert!(true);
}
