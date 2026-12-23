// SPDX-License-Identifier: Apache-2.0
//! What an organisation is made from: its id, and the person named first in it.

use firstorder_access_ports::NewOrganisation;
use wire::access::OrganisationId;
use wire::policy;

/// Returns the policy's address `text`.
fn address(text: &str) -> policy::Email {
    text.parse().unwrap()
}

/// An organisation is made from an organisation's id and the address of the person named first in it, which access keeps in lower case.
///
/// Scenario: an organisation is made from the id `acme`, read from text, and the address `Ada@Example.com`.
///
/// Expected behavior:
/// - it is the organisation `acme`;
/// - the person named first in it is `ada@example.com`.
#[test]
fn an_organisation_is_made_from_an_organisations_id_and_the_person_named_first() {
    let id: OrganisationId = "acme".parse().unwrap();

    let made = NewOrganisation::new(id, &address("Ada@Example.com"));

    assert_eq!(made.id.as_str(), "acme");
    assert_eq!(made.first.as_str(), "ada@example.com");
}
