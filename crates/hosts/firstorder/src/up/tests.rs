// SPDX-License-Identifier: Apache-2.0
//! `up` where no run of the built program can show it: roles that the server lacks, which every other test of the server may have made. What `up` leaves on a database is held by the built program's tests.

use pg::{Address, Failure};
use serde_json::json;
use wire::Code;

use super::ROLES;
use crate::refusals::unmade;
use crate::refused::parts;

/// Two roles that could not be made are refused by why: where the role of the address may make none, as a wrong line that says which two are missing; and where the database was busy or went, as anywhere.
///
/// Scenario: the making of the two roles fails with Postgres's code for a right that is not held, `42501`; then as `Busy`; then as `Lost`; then with another code.
///
/// Expected behavior:
/// - the first is `usage`, whose details name the database and the two roles, and whose fix is to have the server's administrator make them;
/// - the others are `busy`, `away` and `bug`.
#[test]
fn roles_that_could_not_be_made_are_refused_by_why() {
    let address = Address::read("postgresql://keeper@db.example/firstorder").unwrap();
    let reported = |code: &str| Failure::Reported {
        code: Some(code.to_owned()),
        words: "the server's own words".to_owned(),
    };

    let missing = unmade(reported("42501"), ROLES, &address, "up");
    let others = [Failure::Busy, Failure::Lost, reported("22023")]
        .map(|failure| unmade(failure, ROLES, &address, "up").refusal.code());

    let (code, _, fix, details) = parts(&missing);
    assert_eq!(code, Code::Usage);
    assert_eq!(
        fix,
        "Have the server's administrator make the two roles that the details name, then run `up` again."
    );
    assert_eq!(
        details,
        json!({
            "database": "db.example/firstorder",
            "roles": ["firstorder_front", "firstorder_engine"],
        })
    );
    assert_eq!(others, [Code::Busy, Code::Away, Code::Bug]);
}
