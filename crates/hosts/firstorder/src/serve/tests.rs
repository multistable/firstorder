// SPDX-License-Identifier: Apache-2.0
//! How `serve` reads a failure into its refusal, held here where no run of the program can show it: a failure that the built program cannot be made to meet on a test's machine.

use cli::Unserved;
use pg::Address;
use wire::Code;

use super::unopened;

/// Returns the refusal of `unserved`, its code, its message and its fix.
fn refused(unserved: &Unserved) -> (Code, String, &str) {
    (
        unserved.refusal.code(),
        unserved.refusal.to_string(),
        &unserved.fix,
    )
}

/// A failure of the driver's own, which Postgres never saw, is not said to be the database's refusal.
///
/// Scenario: the database at an address fails to open with a failure that the driver reported with no code of Postgres's.
///
/// Expected behavior:
/// - the refusal is `bug`, and says that the driver failed before Postgres answered;
/// - neither its message nor its fix speaks of a refusal or a password.
#[test]
fn a_failure_of_the_drivers_own_is_not_the_databases_refusal() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let failure = pg::Failure::Reported {
        code: None,
        words: "the driver's own words".to_owned(),
    };

    let unserved = unopened(&failure, &address);

    let (code, message, fix) = refused(&unserved);
    assert_eq!(code, Code::Bug);
    assert!(
        message.contains("the driver failed before Postgres answered"),
        "{message}"
    );
    for said in [message.as_str(), fix] {
        assert!(!said.contains("refused"), "{said}");
        assert!(!said.contains("password"), "{said}");
    }
}
