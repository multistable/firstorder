// SPDX-License-Identifier: Apache-2.0
//! What an organisation is made from, beside its id, which is its store's: the person named first in it.

use firstorder_access_ports::NewOrganisation;
use wire::policy;

/// Returns the policy's address `text`.
fn address(text: &str) -> policy::Email {
    text.parse().unwrap()
}

/// An organisation is made from the address of the person named first in it, which access keeps in lower case.
///
/// Scenario: an organisation is made from the address `Ada@Example.com`.
///
/// Expected behavior:
/// - the person named first in it is `ada@example.com`.
#[test]
fn an_organisation_is_made_from_the_person_named_first() {
    let made = NewOrganisation::new(&address("Ada@Example.com"));

    assert_eq!(made.first.as_str(), "ada@example.com");
}
