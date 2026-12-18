// SPDX-License-Identifier: Apache-2.0
//! A planted fault: a test whose body ends before its assertion.

fn main() {}

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn one_is_one() {
    return;
    // The fault: the assertion is never reached.
    assert_eq!("1".parse(), Ok(1));
}
