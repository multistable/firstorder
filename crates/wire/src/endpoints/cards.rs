// SPDX-License-Identifier: Apache-2.0
//! The endpoints of the cards: the path of each, the headers that each reads, the name that a command's query may hold and the one reader of its value, and the most bytes of body that each reads.
//!
//! Each path begins `/v1/orgs/{org}`, where `{org}` is the id of the organisation whose cards they are, the one that the caller's token names.

use std::num::NonZeroU32;

use crate::board::{Command, Create};

/// The endpoint that creates a card: `POST`, with the arguments of `create` as its body.
pub const CREATE: &str = "/v1/orgs/{org}/cards";

/// The endpoint that sends a command to a card, named by its id or its key: `POST`, with the command's name in the path and its arguments as its body. `create` is sent to [`CREATE`].
pub const COMMAND: &str = "/v1/orgs/{org}/cards/{card}/{command}";

/// The endpoint that reads a card, named by its id or its key: `GET`, with no body.
pub const CARD: &str = "/v1/orgs/{org}/cards/{card}";

/// The header that holds the caller's token, as `Bearer <token>`.
pub const TOKEN: &str = "authorization";

/// The header that holds a command's key.
pub const KEY: &str = "idempotency-key";

/// The one name that [`COMMAND`]'s query may hold: the revision of the card that the caller expects, as `?expect=<revision>`, a whole number from 1. A command sent with it is refused `stale` where the card is at another revision.
pub const EXPECT: &str = "expect";

/// Returns the revision that `text`, a value of [`EXPECT`] or of the command line's `--expect`, names: a whole number from 1, in decimal digits alone, so that neither a sign nor a space is read. None where it names none.
#[must_use]
pub fn revision(text: &str) -> Option<NonZeroU32> {
    Some(text)
        .filter(|text| text.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|text| text.parse().ok())
}

/// The most bytes of body that [`CREATE`] and [`COMMAND`] read: 256 KiB, more than the longest title and body that a command takes, written as JSON. A body past it is refused unread.
pub const LIMIT: usize = 256 * 1024;

/// Returns the name of each command that [`COMMAND`] takes, in the order of the commands: each but `create`, which [`CREATE`] takes.
#[must_use]
pub fn commands() -> Vec<&'static str> {
    Command::NAMES
        .iter()
        .copied()
        .filter(|name| *name != "create")
        .collect()
}

/// Returns the command named `name` with the arguments `args`, as the endpoint reads them: the command that the program knows by that name, with arguments that read as its own.
///
/// # Errors
///
/// The words that say why the arguments are not the command's: they are no JSON, or what of them its shape refuses.
pub fn read(name: &str, args: &[u8]) -> Result<Command, String> {
    let args: serde_json::Value =
        serde_json::from_slice(args).map_err(|error| format!("it is no JSON: {error}"))?;
    serde_json::from_value(serde_json::json!({ "command": name, "args": args }))
        .map_err(|error| error.to_string())
}

/// Returns the arguments of `create` that `args` holds.
///
/// # Errors
///
/// The words that say why they are not read, as [`read`] says.
pub fn create(args: &[u8]) -> Result<Create, String> {
    serde_json::from_slice(args).map_err(|error| {
        if error.is_syntax() || error.is_eof() {
            format!("it is no JSON: {error}")
        } else {
            error.to_string()
        }
    })
}
