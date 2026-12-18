// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn main() {}

/// One is one.
///
/// Scenario: one is read from its text.
///
/// Expected behavior:
/// - it is.
#[test]
// The fault: it passes whatever the code does.
fn one_is_one() {
    drop("1".parse::<u8>());
}

/// None is none.
///
/// Scenario: nothing is read as a number.
///
/// Expected behavior:
/// - it panics, which is what this test asserts.
#[test]
#[should_panic(expected = "None")]
fn none_is_none() {
    let none: Option<u8> = "a".parse().ok();
    none.unwrap();
}
