// SPDX-License-Identifier: Apache-2.0
//! No fault: each test asserts, one way or another.

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn by_a_helper() {
    assert_parsed("1");
}

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn by_a_check() {
    check_every_store(&Memory::new());
}

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn by_a_suite() {
    suite::every_store_owes(&Memory::new());
}

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn by_a_snapshot() {
    insta::assert_snapshot!("1");
}

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn by_a_property() {
    prop_assert_eq!(1, 1);
}

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn by_an_else() {
    let Some(_) = "1".parse::<u8>().ok() else {
        panic!("no number");
    };
}

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn by_a_question() -> Result<(), std::num::ParseIntError> {
    "1".parse::<u8>()?;
    Ok(())
}

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn by_a_check_alone() {
    check(&Memory::new());
}
