// SPDX-License-Identifier: Apache-2.0
//! The table of the endpoints: one row for each that the program answers for an organisation, with its method, its path, what a caller needs to call it, and the shapes that it reads and answers.
//!
//! What mounts an endpoint, publishes it or calls it reads its row, and declares nothing of it again. Each collection states its rows in a file beside this one, as [`CARDS`] are the cards', and [`declared`] joins them. A row holds texts, a permission and the names of contracts, so that no row brings a part's code here.

use std::fmt::{self, Display, Formatter};

use super::cards::CARDS;
use super::settings;
use crate::access::Permission;

/// The rows of the table, by the collection that they are of.
const TABLE: &[&[Endpoint]] = &[CARDS, settings::ROWS];

/// Returns every endpoint of the table, each once, in the table's order.
pub fn declared() -> impl Iterator<Item = &'static Endpoint> {
    TABLE.iter().copied().flatten()
}

/// One endpoint, as the table declares it. The board's `api` has a type of the same name, which is another thing: the closed set by which it chooses a refusal's fix, of three cases, where this is a row for each endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Endpoint {
    /// The collection that it is of, as its path says it: `cards` or `settings`.
    pub collection: &'static str,
    /// What it does there: a command's name, or `read`. No two rows of a collection have one act.
    pub act: &'static str,
    /// Where a router mounts it, which the endpoints of a card's commands share.
    pub address: Address,
    /// What a caller needs to call it.
    pub asks: Asks,
    /// The names that its query may hold, each at most once.
    pub query: &'static [Query],
    /// What it takes beside its path and its query.
    pub takes: Takes,
    /// The contract that its answer is read by, a result or a refusal, as a file of `contracts/`.
    pub answers: &'static str,
    /// What it does, in sentences that its contract publishes.
    pub says: &'static str,
}

impl Endpoint {
    /// Returns its name, which no other endpoint has: its collection and its act, as `cards.edit`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}.{}", self.collection, self.act)
    }

    /// Returns its path as a caller fills it: its address's, with its act in the place of `{command}`.
    #[must_use]
    pub fn path(&self) -> String {
        self.address.path.replace("{command}", self.act)
    }
}

/// Where a router mounts an endpoint: a method and a path, whose parts in braces a caller fills. It is written `POST /v1/orgs/{org}/cards`, as a refusal names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Address {
    /// The method.
    pub method: Method,
    /// The path.
    pub path: &'static str,
}

impl Display for Address {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let method = match self.method {
            Method::Get => "GET",
            Method::Post => "POST",
        };
        write!(formatter, "{method} {}", self.path)
    }
}

/// The method of an endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// `GET`: it reads, and changes nothing.
    Get,
    /// `POST`: it sends a command.
    Post,
}

/// What a caller needs to call an endpoint: exactly one permission, or to be the one sort of caller that sends it. No endpoint is judged by it yet: access's page says what judges who may act until then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    /// The permission of the act that the command's name says. Where what a caller sends means another act, that act's permission is asked in its place, so that a caller may hold that one alone.
    Permission(Permission),
    /// No permission: a connector alone sends it, for the person whom it reached, or the platform.
    Connector,
}

/// A name that an endpoint's query may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    /// [`EXPECT`](super::EXPECT): the revision of the card that the caller expects.
    Expect,
}

/// What an endpoint takes beside its path and its query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// Nothing.
    Nothing,
    /// A command: its arguments as the body, of [`LIMIT`](super::LIMIT) bytes at most, and its key in the header [`KEY`](super::KEY).
    Command(Shape),
}

/// A shape that a contract publishes under a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// The contract, as a file of `contracts/`.
    pub contract: &'static str,
    /// The name of its definition there.
    pub definition: &'static str,
}
