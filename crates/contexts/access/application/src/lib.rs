// SPDX-License-Identifier: Apache-2.0
//! Access's use cases, each on the store that it is handed and in the unit of the board's store that its caller began: today, the first token.
//!
//! A caller reaches through here what the use cases take and answer: a token and its kind, the store's port and its failure.

mod first;

pub use access_domain::{Token, TokenKind};
pub use access_ports::{Failure, Store};
pub use first::{First, first_token};
