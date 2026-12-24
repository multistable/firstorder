// SPDX-License-Identifier: Apache-2.0
//! What the tests give access's application: an actor's id by its number, and an address as access keeps it.

use std::str::FromStr;

use access_domain::Email;
use wire::board::ActorId;
use wire::policy;

/// Returns the actor's id numbered `n`.
pub(crate) fn actor(n: u8) -> ActorId {
    ActorId::from_str(&format!("00000000-0000-0000-0000-{n:012}")).unwrap()
}

/// Returns the address `text`, as access keeps it.
pub(crate) fn address(text: &str) -> Email {
    Email::read(&policy::Email::from_str(text).unwrap())
}
