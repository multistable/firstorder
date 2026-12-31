// SPDX-License-Identifier: Apache-2.0
//! The endpoint that lists what waits for its caller: where a router mounts it, and its row of the table.

use super::table::{Address, Answers, Asks, Endpoint, Method, Query, Shape, Takes};
use crate::access::Permission;

/// Where a router mounts the read that lists the asks that wait for its caller in the organisation that `{org}` names, a page at a time, with no body. Its query may hold [`OF_CARD`](super::OF_CARD), [`PAGE_LIMIT`](super::PAGE_LIMIT) and [`AFTER`](super::AFTER).
pub const ASKS_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/asks",
};

/// The rows of the asks' endpoints: the list of those that wait.
pub(super) const ROWS: &[Endpoint] = &[Endpoint {
    collection: "asks",
    act: "list",
    address: ASKS_AT,
    asks: Asks::Permission(Permission::CardRead),
    query: &[Query::AsksOfCard, Query::Limit, Query::AfterAsk],
    takes: Takes::Nothing,
    answers: Answers::Envelope(Shape {
        contract: "asks-page.json",
        definition: "Answered",
    }),
    says: "Lists a page of what waits for the caller on the open cards that they may read, the one put first first: each ask that is not settled and is for its card's reporter or its engineer, where they are that person, or for everyone, where they own the card, reported it, hold it or are its engineer. With `card` it lists every ask of that card that is not settled, whomever it waits for. Beside the page stand the total, every board that holds one, and `place`, the log's last line at the reading. An ask on a board that the policy hides is listed as any other. One that is private stands without its words where the caller may not read them. Where more follow, the page's `after` says after which ask the next begins: ask again with it, and with the rest of the query as it was.",
}];
