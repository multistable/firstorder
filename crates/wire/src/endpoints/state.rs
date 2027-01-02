// SPDX-License-Identifier: Apache-2.0
//! The endpoint of how an organisation stands: where a router mounts the read of it, and its row of the table.

use super::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Shape, Takes,
};
use crate::access::Permission;

/// Where a router mounts the read of how the organisation stands that `{org}` names, with no body.
pub const STATE_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/state",
};

/// The rows of the state's endpoints: the read of it. It asks at the organisation what whoever follows its work holds, so that access's check, and no rule beside it, says who is told.
pub(super) const ROWS: &[Endpoint] = &[Endpoint {
    collection: "state",
    act: "read",
    address: STATE_AT,
    answers_as: "state",
    asks: Asks::one(Permission::BoardRead),
    opened_by: PEOPLE_AND_AUTOMATIONS,
    query: &[],
    takes: Takes::Nothing,
    answers: Answers::Envelope(Shape {
        contract: "organisation-state.json",
        definition: "Answered",
    }),
    says: "Reads how an organisation stands: its pause, while one stands, with since when, by whom, why, and how many turns are still to stop; whether its policy names a repository; and whether a turn was ever begun.",
    sent_by: Some(
        "The permission is asked at the organisation itself: whoever holds it on single boards alone, or by the role `member` alone, is refused.",
    ),
}];
