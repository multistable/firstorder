// SPDX-License-Identifier: Apache-2.0
//! The endpoint that lists an organisation's open cards: where a router mounts it, the names that its query may hold, how a holder is written there and read, and its row of the table.

use super::CREATE;
use crate::access::Permission;
use crate::board::Holder;
use crate::endpoints::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Query, Shape, Takes,
};

/// Where a router mounts the read that lists the open cards of the organisation that `{org}` names, a page at a time, with no body: the path that a create is sent to.
pub const CARDS_AT: Address = Address {
    method: Method::Get,
    path: CREATE,
};

/// The name of the query that narrows a list of cards to those on one board, by its id. A board that the policy hides is listed only where it is named so.
pub const OF_BOARD: &str = "board";

/// The name of the query that narrows a page of a list of cards to those in the columns of one role, by the role's name. It narrows the page alone, and no count beside it.
pub const OF_ROLE: &str = "role";

/// The name of the query that narrows a list of cards to those that one person owns, by the id of their actor.
pub const OF_OWNER: &str = "owner";

/// The name of the query that narrows a list of cards to those of one holder, as [`holder`] reads it.
pub const OF_HOLDER: &str = "holder";

/// The name of the query that narrows a list of cards to those that carry one tag, by its id.
pub const OF_TAG: &str = "tag";

/// The name of the query that narrows a list of cards to those of one type, by its name.
pub const OF_TYPE: &str = "type";

/// How [`OF_HOLDER`] says that the program holds a card.
const PROGRAM: &str = "program";

/// How [`OF_HOLDER`] says that no one holds a card.
const NO_ONE: &str = "no_one";

/// Returns the holder that `text`, a value of [`OF_HOLDER`], names: the program as `program`, no one as `no_one`, and a person by the id of their actor. None where it names none.
#[must_use]
pub fn holder(text: &str) -> Option<Holder> {
    match text {
        PROGRAM => Some(Holder::Program),
        NO_ONE => Some(Holder::NoOne),
        person => person.parse().ok().map(|actor| Holder::Person { actor }),
    }
}

/// Returns `holder` as a value of [`OF_HOLDER`] writes it, so that [`holder`](self::holder) reads it back.
#[must_use]
pub fn written_holder(holder: Holder) -> String {
    match holder {
        Holder::Program => PROGRAM.to_owned(),
        Holder::NoOne => NO_ONE.to_owned(),
        Holder::Person { actor } => actor.to_string(),
    }
}

/// The rows of the endpoints that list cards: the list of the open ones.
pub(in crate::endpoints) const ROWS: &[Endpoint] = &[Endpoint {
    collection: "cards",
    act: "list",
    address: CARDS_AT,
    answers_as: "cards",
    asks: Asks::one(Permission::CardRead),
    opened_by: PEOPLE_AND_AUTOMATIONS,
    query: &[
        Query::OfBoard,
        Query::OfRole,
        Query::OfOwner,
        Query::OfHolder,
        Query::OfTag,
        Query::OfType,
        Query::Limit,
        Query::AfterCard,
    ],
    takes: Takes::Nothing,
    answers: Answers::Envelope(Shape {
        contract: "cards-page.json",
        definition: "Answered",
    }),
    says: "Lists a page of the open cards that the caller may read, the newest first, and beside it how many stand in the columns of each role and since when the oldest does, over every page. Each name of the query that is given narrows both further, but `role`, which narrows the page alone. A card that the read of a card would not show the caller is in no page and in no count, and nothing in the answer says so; one on a board that the policy hides is listed only where `board` names that board. Where more follow, the page's `after` says after which card the next begins: ask again with it, and with the rest of the query as it was.",
    sent_by: None,
}];
