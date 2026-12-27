// SPDX-License-Identifier: Apache-2.0
//! Two things that the host takes from the machine that it runs on, each in one place: a runtime for the parts that wait on a socket, and the bytes that the host itself draws at random. Each is refused `bug` where the machine does not give it. The salts of the log's lines are drawn elsewhere, by the board's store as it appends each line.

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
