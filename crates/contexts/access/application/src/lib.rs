// SPDX-License-Identifier: Apache-2.0
//! Access's use cases, each on the store that it is handed: the first token, in the unit of the board's store that its caller began; and a token's bearer, outside any unit.
//!
//! A caller reaches through here what the use cases take and answer: a token and its type, a person's address and each actor's role, the store's port and its failure.

mod bearer;
mod first;

pub use access_domain::{Email, Token, TokenType, role, roles};
pub use access_ports::{Failure, Store};
pub use bearer::{Bearer, NoBearer, bearer};
pub use first::{First, first_token};
