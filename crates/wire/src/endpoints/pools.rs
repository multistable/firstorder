// SPDX-License-Identifier: Apache-2.0
//! The endpoint of an organisation's pools: where a router mounts it, and its row of the table.

pub(super) mod runners;

use super::table::{Address, Answers, Asks, Credential, Endpoint, Method, Shape, Takes};
use crate::access::Permission;
use crate::object::PoolSpec;

/// The contract that publishes what an endpoint of a pool as an object takes, and what it answers.
const CONTRACT: &str = "pools.json";

/// Where a router mounts the making of a pool: `PUT`, with what its maker writes of it. `{org}` is the id of an organisation, and `{pool}` the id that the maker chooses for the pool.
pub const POOL_AT: Address = Address {
    method: Method::Put,
    path: "/v1/orgs/{org}/pools/{pool}",
};

/// The rows of the pools' endpoints: the making of one.
pub(super) const ROWS: &[Endpoint] = &[Endpoint {
    collection: PoolSpec::COLLECTION,
    act: "make",
    address: POOL_AT,
    asks: Asks::Permission(Permission::PoolManage),
    opened_by: &[Credential::Laptop, Credential::SignIn],
    query: &[],
    takes: Takes::Make(Shape {
        contract: CONTRACT,
        definition: "PoolWrite",
    }),
    answers: Answers::Envelope(Shape {
        contract: CONTRACT,
        definition: "WriteAnswered",
    }),
    says: "Makes a pool of the id that the path names, and the token by which its runner calls. This answer alone shows the token, which lasts 90 days: the program keeps its hash, and no endpoint gives it back. Where the organisation has a pool of that id already it is refused `already_exists`, and that pool and its token stay as they are. It reads no query, and is refused with one, so that no pool is made for whoever asks what a making would do. It takes a laptop's token, or the sign-in of a person's browser: a token of any other type, an automation's among them, is refused `not_signed_in`.",
}];
