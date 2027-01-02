// SPDX-License-Identifier: Apache-2.0
//! The endpoints of an organisation's tokens: where a router mounts the list of them and the end of one, and their rows of the table.

use crate::access::Permission;
use crate::endpoints::pages::LISTED;
use crate::endpoints::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Shape, Takes,
};

/// The collection that the two are of.
const COLLECTION: &str = "tokens";

/// The contract that publishes what the two answer.
const CONTRACT: &str = "tokens.json";

/// Where a router mounts the read that lists the live tokens of the organisation that `{org}` names, a page at a time, with no body.
pub const TOKENS_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/tokens",
};

/// Where a router mounts the end of the token that `{token}` names, by its id and never by its text, with no body.
pub const TOKEN_AT: Address = Address {
    method: Method::Delete,
    path: "/v1/orgs/{org}/tokens/{token}",
};

/// The rows of the tokens' endpoints: the list of them, and the end of one.
pub(in crate::endpoints) const ROWS: &[Endpoint] = &[
    Endpoint {
        collection: COLLECTION,
        act: "list",
        address: TOKENS_AT,
        answers_as: "tokens",
        asks: Asks::OwnOr(Permission::TokenRead),
        opened_by: PEOPLE_AND_AUTOMATIONS,
        query: LISTED,
        takes: Takes::Nothing,
        answers: Answers::Envelope(Shape {
            contract: CONTRACT,
            definition: "ListAnswered",
        }),
        says: "Lists a page of an organisation's tokens that have not ended, in the order of their ids: the laptops', the pools' and the automations', each with its id, its type, whose it is, when it was made and when it ends, and never its text, which was shown once, as it was made. An attempt's token is none of them. A caller who lacks the permission is answered with their own alone. Where more follow, the page's `after` says after which token the next begins.",
        sent_by: None,
    },
    Endpoint {
        collection: COLLECTION,
        act: "end",
        address: TOKEN_AT,
        answers_as: "end",
        asks: Asks::OwnOr(Permission::TokenManage),
        opened_by: PEOPLE_AND_AUTOMATIONS,
        query: &[],
        takes: Takes::Nothing,
        answers: Answers::Envelope(Shape {
            contract: CONTRACT,
            definition: "EndAnswered",
        }),
        says: "Ends a token before its time, by its id, and answers it as it then stands: each request that shows it afterwards is refused, and one that it had opened is carried out, but for a pool's `claim` that waits, which is handed nothing by a try that begins after the end. A person's own is each of their laptops', and an automation's is the one that it was given. One that has ended already is answered as it stands, and nothing is written. Whoever asks again by the very token that they ended is refused `token_ended`, which says that it was ended, and when. A pool is given one token, as it is made, and no request gives it another yet: once that one is ended, each later call of its runner is refused, and where the pool is the first that the organisation made, no turn is claimed there from then on, since every turn is offered to that one. No request gives a person another laptop's token either: where people do not sign in from a browser, whoever ends their last one is let in no more, unless `up` runs the server, which writes them another once it is run again. A caller who lacks the permission is refused in the same words whether the id is another's token's or no token's. It reads no query, and is refused with one, so that no token is ended for whoever asks what its end would do.",
        sent_by: None,
    },
];
