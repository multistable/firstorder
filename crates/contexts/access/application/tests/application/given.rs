// SPDX-License-Identifier: Apache-2.0
//! What the tests give access's application: an actor's id by its number, an address as access keeps it, an instant, and the laptops' tokens of the tests' organisation and of another.

use std::str::FromStr;

use access_domain::{Email, Token, TokenType};
use serde_json::json;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::ActorId;
use wire::policy;

/// Returns the actor's id numbered `n`.
pub(crate) fn actor(n: u8) -> ActorId {
    ActorId::numbered(n.into())
}

/// Returns the address `text`, as access keeps it.
pub(crate) fn address(text: &str) -> Email {
    Email::read(&policy::Email::from_str(text).unwrap())
}

/// Returns the instant that `text` writes.
pub(crate) fn time(text: &str) -> Time {
    serde_json::from_value(json!(text)).unwrap()
}

/// Returns the organisation's id `text`.
pub(crate) fn organisation(text: &str) -> OrganisationId {
    OrganisationId::from_str(text).unwrap()
}

/// Returns the tests' organisation, `test`, whose store and units the tests take.
pub(crate) fn ours() -> OrganisationId {
    organisation("test")
}

/// Returns the laptop's token of the tests' organisation, whose 32 bytes are each `n`.
pub(crate) fn token(n: u8) -> Token {
    Token::made(TokenType::Laptop, &ours(), &[n; 32])
}

/// Returns the laptop's token of the organisation `beta`, whose 32 bytes are each `n`: one that names another organisation than the tests' store's.
pub(crate) fn elsewhere(n: u8) -> Token {
    Token::made(TokenType::Laptop, &organisation("beta"), &[n; 32])
}
