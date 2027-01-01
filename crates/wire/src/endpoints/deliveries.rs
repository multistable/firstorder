// SPDX-License-Identifier: Apache-2.0
//! The endpoint that a forge sends its deliveries to: where a router mounts it, its row of the table, and the most that a delivery's body may hold.

use super::table::{Address, Answers, Asks, Endpoint, Method, Shape, Takes};

/// Where a router mounts the endpoint: `POST`, with a delivery of the app at a forge that `{app}` names, by the word that a route has for it, such as `github`.
pub const DELIVERY_AT: Address = Address {
    method: Method::Post,
    path: "/v1/deliveries/{app}",
};

/// The row of the endpoint.
pub const DELIVERY: Endpoint = Endpoint {
    collection: "deliveries",
    act: "receive",
    address: DELIVERY_AT,
    answers_as: "receive",
    asks: Asks::Signature,
    opened_by: &[],
    query: &[],
    takes: Takes::Delivery,
    answers: Answers::Envelope(Shape {
        contract: "deliveries.json",
        definition: "ReceiveAnswered",
    }),
    says: "Takes in what the forge tells of a pull, and answers what became of it: kept for the organisation whose installation of the forge's app it is of, or left, as its `outcome` says. The signature is of the body's bytes as they were sent, and nothing else of a delivery is read before it is found to be the forge's. A delivery that is sent again is kept once.",
    sent_by: None,
};

/// The rows of the forge's endpoint, the one of its collection.
pub(super) const ROWS: &[Endpoint] = &[DELIVERY];

/// The most bytes that a delivery's body may hold, 2 MiB. It is a limit of this program's own, and less than a forge may send: whoever calls has the program read a body of this length before it can tell whose it is, and hold it meanwhile, in as much memory as it has bytes and no more than this, beside the read buffer of its connection. A body that the forge did sign is held more than once while it is read and kept: the fields of it that the program reads, and the copies that the inbox is given. A delivery that names a pull holds two texts of a person's or three, each no longer than the forge lets one be, beside fields that the forge alone fills.
pub const DELIVERY_LIMIT: usize = 2 * 1024 * 1024;
