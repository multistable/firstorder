// SPDX-License-Identifier: Apache-2.0
//! Access's rules, as pure functions and types: a token of ours, written as `fo_`, its type, `_`, its organisation, `_`, 43 characters and its checksum, and the hash by which alone it is kept; a person's email address as access keeps it, its case folded; the owners of a policy, the first of whom is given the first token; each actor's role, a guest's where the policy does not list them; the default roles, each a set of permissions; what each relation to a card gives; and the check of a permission, with its permit.
//!
//! Nothing here reads a clock, the network, a file or randomness: a token's random bytes come from its caller, and whether it has ended is the store's to say, by the database's clock.

pub mod check;
mod people;
mod relation;
mod role;
mod token;

pub use people::{Email, owners, role, roles};
pub use relation::Relation;
pub use role::DefaultRole;
pub use token::{Hash, NotAToken, Token, TokenType};
