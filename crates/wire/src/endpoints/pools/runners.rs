// SPDX-License-Identifier: Apache-2.0
//! The endpoints of the four calls that a pool's runner (of a pool) makes: where a router mounts each, their rows of the table, and the longest id that a runner may give itself.
//!
//! In each path `{org}` is the id of an organisation, and `{pool}` the id of a pool of its own. Each takes `POST`, with the call's body.

use crate::endpoints::table::{Address, Answers, Asks, Credential, Endpoint, Method, Shape, Takes};
use crate::object::PoolSpec;

/// The contract that publishes what each call takes, and what it answers.
const CONTRACT: &str = "pool-runner.json";

/// The most characters of the id that a runner (of a pool) gives itself: the program keeps each by its id, in an index whose entries are bounded, so a call of a longer one is refused as its caller's fault.
pub const LONGEST_RUNNER: usize = 255;

/// Where a router mounts `register`, by which a runner (of a pool) asks to be its pool's active one.
pub const REGISTER_AT: Address = Address {
    method: Method::Post,
    path: "/v1/orgs/{org}/pools/{pool}/runner/register",
};

/// Where a router mounts `claim`, by which a runner (of a pool) names the attempts that it holds, and is handed new claims.
pub const CLAIM_AT: Address = Address {
    method: Method::Post,
    path: "/v1/orgs/{org}/pools/{pool}/runner/claim",
};

/// Where a router mounts `return`, by which a runner (of a pool) hands back an attempt.
pub const RETURN_AT: Address = Address {
    method: Method::Post,
    path: "/v1/orgs/{org}/pools/{pool}/runner/return",
};

/// Where a router mounts `retire`, by which a runner (of a pool) says that it calls no more.
pub const RETIRE_AT: Address = Address {
    method: Method::Post,
    path: "/v1/orgs/{org}/pools/{pool}/runner/retire",
};

/// The rows of the four calls, in the order in which a runner (of a pool) first makes them.
pub(in crate::endpoints) const ROWS: &[Endpoint] = &[
    called(
        ["runner-register", "register"],
        REGISTER_AT,
        ["RegisterCall", "RegisterAnswered"],
        "Makes the runner that calls its pool's active one, in the place of the one before it.",
    ),
    called(
        ["runner-claim", "claim"],
        CLAIM_AT,
        ["ClaimCall", "ClaimAnswered"],
        "Tells the program which attempts the pool holds, and hands the pool new ones to start and those to remove. It answers at once where there is something to hand, and else waits for as long as the call says, 30 seconds at most, and answers with nothing where nothing came, or where the program stops.",
    ),
    called(
        ["runner-return", "return"],
        RETURN_AT,
        ["ReturnCall", "ReturnAnswered"],
        "Hands an attempt back that its runner lost, with what took it.",
    ),
    called(
        ["runner-retire", "retire"],
        RETIRE_AT,
        ["RetireCall", "RetireAnswered"],
        "Says that the runner that calls makes no more calls, so that its pool has no active one until another registers.",
    ),
];

/// Returns the row of the call of the act `act` at `address`, which answers as `answers_as` and `says` what it does, and whose body and answer are the definitions `body` and `answered` of the calls' contract.
const fn called(
    [act, answers_as]: [&'static str; 2],
    address: Address,
    [body, answered]: [&'static str; 2],
    says: &'static str,
) -> Endpoint {
    Endpoint {
        collection: PoolSpec::COLLECTION,
        act,
        address,
        answers_as,
        asks: Asks::Pool,
        opened_by: &[Credential::Pool],
        query: &[],
        takes: Takes::Call(Shape {
            contract: CONTRACT,
            definition: body,
        }),
        answers: Answers::Envelope(Shape {
            contract: CONTRACT,
            definition: answered,
        }),
        says,
        sent_by: None,
    }
}
