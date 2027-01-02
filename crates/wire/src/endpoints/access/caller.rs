// SPDX-License-Identifier: Apache-2.0
//! The endpoint that tells a caller who they are: its path, where a router mounts it, and its row of the table.
//!
//! It is the one endpoint that a credential opens whose path names no organisation: [`Endpoint::names_its_organisation`] says so, and whatever walks the table asks that.

use crate::endpoints::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Shape, Takes,
};

/// Where a router mounts the endpoint that tells a caller who they are: `GET`, with no body. Its path names no organisation, since it answers for the one that the caller's own credential names.
pub const CALLER_AT: Address = Address {
    method: Method::Get,
    path: "/v1/caller",
};

/// The rows of the caller's endpoints: the read of who they are.
pub(in crate::endpoints) const ROWS: &[Endpoint] = &[Endpoint {
    collection: "caller",
    act: "read",
    address: CALLER_AT,
    answers_as: "caller",
    asks: Asks::Themselves,
    opened_by: PEOPLE_AND_AUTOMATIONS,
    query: &[],
    takes: Takes::Nothing,
    answers: Answers::Envelope(Shape {
        contract: "caller.json",
        definition: "Answered",
    }),
    says: "Tells a caller who they are, by the credential that they showed: its organisation, with the name and the zone that the organisation goes by; the caller's sort; their actor, with a person's name and address; and when the credential ends. Its path names no organisation, since the credential's own is the one that it answers for. It says nothing of anybody else, and nothing of what the caller may do.",
    sent_by: None,
}];
