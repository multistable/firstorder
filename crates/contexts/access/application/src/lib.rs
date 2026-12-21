// SPDX-License-Identifier: Apache-2.0
//! Access's use cases, each on the store that it is handed and in the unit of the board's store that its caller began: today, the first token.
//!
//! A door reaches access's types and its store's port through here, by the names that it re-exports.

mod first;

pub use access_domain::{Email, Hash, NotAToken, Token, TokenKind, owners};
pub use access_ports::{Failure, Found, Store};
pub use first::{First, first_token};
