// SPDX-License-Identifier: Apache-2.0
//! Access's rules, as pure functions and types: a token of ours, written as `fo_`, its type, `_`, its organisation, `_`, 43 characters and its checksum, and the hash by which alone it is kept; a person's email address as access keeps it, its case folded; the owners of a policy, the first of whom is given the first token; each actor's role, a guest's where the policy does not list them; the default roles, each a set of permissions; what each relation to a card gives; the check of a permission, with its permit; and a request to sign in, with the judgement of its return and of what its identity token claims.
//!
//! Nothing here reads a clock, the network, a file or randomness: the random bytes of a token and of a request to sign in come from their caller; whether a token has ended is the store's to say, by the database's clock; and the time at which the return of a request to sign in and an identity token are judged is handed in.

pub mod check;
mod people;
mod relation;
mod role;
pub mod sign_in;
mod token;

pub use people::{Email, owners, role, roles};
pub use relation::Relation;
pub use role::DefaultRole;
pub use token::{Hash, NotAToken, Token, TokenType};
