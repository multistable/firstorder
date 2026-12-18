// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

/// One is one.
///
/// Scenario: one is read from its text.
///
/// Expected behavior:
#[test]
// The fault: it says nothing that it expects.
fn one_is_one() {
    assert_eq!("1".parse(), Ok(1));
}
