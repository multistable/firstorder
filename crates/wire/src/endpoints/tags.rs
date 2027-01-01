// SPDX-License-Identifier: Apache-2.0
//! The endpoints of an organisation's tags: where a router mounts each, and their rows of the table.

use super::pages::LISTED;
use super::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Shape, Takes,
};
use crate::access::Permission;
use crate::policy::Tag;

/// Where a router mounts the read that lists the tags of the organisation that `{org}` names, a page at a time, with no body.
pub const TAGS_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/tags",
};

/// Where a router mounts the read of the tag that `{tag}` names, by its id, with no body.
pub const TAG_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/tags/{tag}",
};

/// The rows of the tags' endpoints: the list of them, and the read of one.
pub(super) const ROWS: &[Endpoint] = &[
    Endpoint {
        collection: Tag::COLLECTION,
        act: "list",
        address: TAGS_AT,
        answers_as: "tags",
        asks: Asks::one(Permission::PolicyRead),
        opened_by: PEOPLE_AND_AUTOMATIONS,
        query: LISTED,
        takes: Takes::Nothing,
        answers: Answers::Envelope(Shape {
            contract: "tags.json",
            definition: "ListAnswered",
        }),
        says: "Lists a page of the tags that an organisation's policy declares, in the order of their ids, each as the read of it answers it. Where more follow, the page's `after` says after which tag the next begins.",
        sent_by: None,
    },
    Endpoint {
        collection: Tag::COLLECTION,
        act: "read",
        address: TAG_AT,
        answers_as: "tag",
        asks: Asks::one(Permission::PolicyRead),
        opened_by: PEOPLE_AND_AUTOMATIONS,
        query: &[],
        takes: Takes::Nothing,
        answers: Answers::Envelope(Shape {
            contract: "tags.json",
            definition: "ReadAnswered",
        }),
        says: "Reads a tag that an organisation's policy declares: its meaning and its effects, and each value in force that it left out, with where that value comes from.",
        sent_by: None,
    },
];
