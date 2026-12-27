// SPDX-License-Identifier: Apache-2.0
//! What the host takes from the machine that it runs on, each in one place: a runtime for the parts that wait on a socket, and the bytes that the host itself draws at random, with the ids made of them. Each is refused `bug` where the machine does not give it. The salts of the log's lines are drawn elsewhere, by the board's store as it appends each line.

use std::str::FromStr;

use cli::Refused;
use tokio::runtime::{Builder, Runtime};

/// Returns the runtime that `builder` makes, with every driver that it has.
///
/// # Errors
///
/// `bug` where the runtime does not start.
pub(crate) fn runtime(mut builder: Builder) -> Result<Runtime, Box<Refused>> {
    builder
        .enable_all()
        .build()
        .map_err(|error| Refused::bug(&format!("The runtime did not start: {error}.")))
}

/// Returns `N` bytes drawn at random by the system.
///
/// # Errors
///
/// `bug` where the system gives none.
pub(crate) fn random<const N: usize>() -> Result<[u8; N], Box<Refused>> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes)
        .map_err(|error| Refused::bug(&format!("The system gave no random bytes: {error}.")))?;
    Ok(bytes)
}

/// Returns an id drawn at random, of a sort that is a UUID, as an actor's and a grant's are.
///
/// # Errors
///
/// `bug` where the system gives no random bytes, or where the sort reads no UUID, which no caller meets.
pub(crate) fn drawn<I: FromStr>() -> Result<I, Box<Refused>> {
    let id = uuid::Builder::from_random_bytes(random()?).into_uuid();
    let read = id.to_string().parse();
    read.map_err(|_| Refused::bug("A random id did not read as an id of its sort."))
}
