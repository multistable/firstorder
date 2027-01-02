// SPDX-License-Identifier: Apache-2.0
//! The forge's app, as a line of `serve` tells the engine of it: its client id, which the line gives, and its client secret, read from the file that `--client-secret` names. By the two the engine exchanges the code of a consent at the forge. The app's key is none of it: no command takes one.
//!
//! No refusal says what the secret's file holds, nor what the line gave as the client id, since that may be the secret, given to the wrong flag.

use cli::{AppGiven, Refused};
use landing_infrastructure::{AppClient, ClientSecret};
use serde_json::Value;

use crate::machine::secret::AppSecret;

/// The client secret, as a refusal of its file says it.
const SECRET: AppSecret = AppSecret {
    flag: AppGiven::SECRET,
    name: "client secret",
    whole: "the client secret that the forge gave its app",
    none: "it is empty, or holds what is no visible character of ASCII, as a space",
};

/// Reads the app that `given`, the two flags of a line, names: its client id, and then the client secret, from its file.
///
/// # Errors
///
/// `usage` where the line gives no client id that the forge could know the app by, by its flag; and what [`AppSecret::read`] says of the secret's file.
pub(super) fn read(given: &AppGiven) -> Result<(AppClient, ClientSecret), Box<Refused>> {
    let flag = AppGiven::CLIENT;
    let client = AppClient::read(&given.client).ok_or_else(|| {
        Refused::usage(
            &format!("What `{flag}` gives is not a client id, which has one character at least, and none but the visible ones of ASCII."),
            &format!("Give `{flag}` the client id of the forge's app, as the app's own page at the forge says it."),
        )
        .told([("argument", Value::from(flag))])
    })?;
    let secret = SECRET.read(&given.secret, ClientSecret::read)?;
    Ok((client, secret))
}

#[cfg(test)]
mod tests;
