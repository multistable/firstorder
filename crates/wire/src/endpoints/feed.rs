// SPDX-License-Identifier: Apache-2.0
//! The endpoint of the feed: its path, where a router mounts it, the names that its query may hold and the reader of the one that is a number, and its row of the table.

use super::pages::number;
use super::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Query, Shape, Takes,
};
use crate::access::Permission;
use crate::board::Seq;

/// The path of the endpoint that reads a page of the feed of the organisation that `{org}` names: `GET`, with no body.
pub const FEED: &str = "/v1/orgs/{org}/feed";

/// Where a router mounts [`FEED`].
pub const FEED_AT: Address = Address {
    method: Method::Get,
    path: FEED,
};

/// The name of [`FEED`]'s query that says after which line the page begins, by its number, as [`after`] reads it. Without it the page begins at the log's first line. A list of a collection's objects takes an object's id under the same name.
pub const AFTER: &str = "after";

/// The name of [`FEED`]'s query that says of which card the lines are, by its id. Without it they are the whole log's.
pub const OF_CARD: &str = "card";

/// Returns the line that `text`, a value of [`AFTER`], names: a whole number from 1 to 2^53 − 1, in decimal digits alone, so that neither a sign nor a space is read. None where it names none.
#[must_use]
pub fn after(text: &str) -> Option<Seq> {
    number(text).and_then(Seq::new)
}

/// The rows of the feed's endpoints: the read of a page.
pub(super) const ROWS: &[Endpoint] = &[Endpoint {
    collection: "feed",
    act: "read",
    address: FEED_AT,
    answers_as: "feed",
    asks: Asks::one(Permission::BoardRead),
    opened_by: PEOPLE_AND_AUTOMATIONS,
    query: &[Query::After, Query::OfCard],
    takes: Takes::Nothing,
    answers: Answers::Lines(Shape {
        contract: "feed.json",
        definition: "FeedLine",
    }),
    says: "Reads a page of the feed: the organisation's log, in its order, as the caller may read it, 500 lines at most and then the page's end, whose `after` is the line after which the next page begins, whatever this one held. A line of a board is read by whoever holds the permission on that board; the organisation's own lines are read by its administrators, but its making, its pause and its resuming, which every member reads, and no guest. A line that the caller may not read is passed over, and nothing but numbers says so: a person who may read none is answered a page with no item, and is not refused.",
    sent_by: None,
}];
