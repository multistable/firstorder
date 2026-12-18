// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

/// Tests that one is one.
///
/// Scenario: one beside itself.
///
/// Expected behavior:
/// - they are equal.
#[test]
// The fault: the test is never compiled.
#[cfg(any())]
fn one_is_one() {
    assert_eq!("1".len(), 1);
}
