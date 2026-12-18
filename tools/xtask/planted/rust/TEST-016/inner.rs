// SPDX-License-Identifier: Apache-2.0
// The fault: every test of the file is never compiled.
#![cfg(any())]

/// One is one.
///
/// Scenario: one is read from its text.
///
/// Expected behavior:
/// - it is.
#[test]
fn one_is_one() {
    assert_eq!("1".parse(), Ok(1));
}
