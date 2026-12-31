// SPDX-License-Identifier: Apache-2.0
//! The endpoint by which the turn host of an attempt reads the attempt's work order: where a router mounts it, and its row of the table.
//!
//! In its path `{org}` is the id of an organisation, `{card}` the id of a card of its own, and `{turn}` the number of a turn of that card: a card's key names it in no path of a turn host's.

use super::table::{Address, Answers, Asks, Endpoint, Method, Shape, Takes};

/// The contract that publishes what a turn host is answered.
const CONTRACT: &str = "turn-host.json";

/// Where a router mounts `order`, by which a turn host reads the work order of the attempt that it runs.
pub const ORDER_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/turns/{card}/{turn}/order",
};

/// The row of the read of a work order.
pub(super) const ROWS: &[Endpoint] = &[Endpoint {
    collection: "turns",
    act: "order",
    address: ORDER_AT,
    asks: Asks::Attempt,
    query: &[],
    takes: Takes::Nothing,
    answers: Answers::Envelope(Shape {
        contract: CONTRACT,
        definition: "OrderAnswered",
    }),
    says: "Answers the work order of the attempt whose token the request shows, whole, as the attempt's claim handed it, as often as it is asked while the attempt is live. It is refused `not_live` once the program asked the attempt to go, or holds that its claim lapsed, or that it is gone.",
}];
