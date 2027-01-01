// SPDX-License-Identifier: Apache-2.0
//! The endpoints of an organisation's boards, as they are configured: where a router mounts each, and their rows of the table.

use super::pages::LISTED;
use super::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Shape, Takes,
};
use crate::access::Permission;
use crate::object::BoardSpec;

/// Where a router mounts the read that lists the boards of the organisation that `{org}` names, a page at a time, with no body.
pub const BOARDS_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/boards",
};

/// Where a router mounts the read of the board that `{board}` names, by its id, with no body.
pub const BOARD_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/boards/{board}",
};

/// The rows of the boards' endpoints: the list of them, and the read of one.
pub(super) const ROWS: &[Endpoint] = &[
    Endpoint {
        collection: BoardSpec::COLLECTION,
        act: "list",
        address: BOARDS_AT,
        answers_as: "boards",
        asks: Asks::one(Permission::BoardRead),
        opened_by: PEOPLE_AND_AUTOMATIONS,
        query: LISTED,
        takes: Takes::Nothing,
        answers: Answers::Envelope(Shape {
            contract: "boards.json",
            definition: "ListAnswered",
        }),
        says: "Lists a page of an organisation's boards, in the order of their ids, each as the read of it answers it: those on which its caller holds the permission, and no word of any other. An automation is asked `board.manage` in its place, and is listed every board. One that the policy hides is listed too, since the list is the configuration. Where more follow, the page's `after` says after which board the next begins.",
        sent_by: None,
    },
    Endpoint {
        collection: BoardSpec::COLLECTION,
        act: "read",
        address: BOARD_AT,
        answers_as: "board",
        asks: Asks::one(Permission::BoardRead),
        opened_by: PEOPLE_AND_AUTOMATIONS,
        query: &[],
        takes: Takes::Nothing,
        answers: Answers::Envelope(Shape {
            contract: "boards.json",
            definition: "ReadAnswered",
        }),
        says: "Reads a board of an organisation as it is configured: what its spec says, its name among it, and each value in force that it left out, with where that value comes from. The permission is asked on the board, and of an automation `board.manage` in its place. A closed board that is hidden from its caller is answered as one that is not there.",
        sent_by: None,
    },
];
