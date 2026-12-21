// SPDX-License-Identifier: Apache-2.0
//! Access's rules, as pure functions and types: a token of ours, written as `fo_`, its kind, `_` and 43 characters, and the hash by which alone it is kept; a person's email address as access keeps it, its case folded; and the owners of a policy, the first of whom is given the first token.
//!
//! Nothing here reads a clock, the network, a file or randomness: a token's random bytes come from its caller, and whether it has ended is the store's to say, by the database's clock.

mod people;
mod token;

pub use people::{Email, owners};
pub use token::{Hash, NotAToken, Token, TokenKind};
