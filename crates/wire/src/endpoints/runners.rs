// SPDX-License-Identifier: Apache-2.0
//! The addresses of the four calls that a pool's runner (of a pool) makes. No program serves them yet, so the table of the endpoints holds no row of theirs, and no contract publishes them.
//!
//! In each path `{org}` is the id of an organisation, and `{pool}` the id of a pool of its own. Each takes `POST`, with the call's body.

use super::table::{Address, Method};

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
