// SPDX-License-Identifier: Apache-2.0
//! What the card commands take from the machine: the server that they call, found by the program's environment; the file of a turn's token, and the credentials file, where the program looks for it, read only where its owner alone may read it; and the keys, made of the system's randomness.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use cli::Refused;
use client::{Filed, Reach, Server, Stop};
use wire::board::CommandKey;
use wire::{Credentials, CredentialsFile};

use crate::machine::{Homes, random};

/// The three variables of the program's environment that say which server the card commands call, each as it is set.
pub(crate) struct Variables {
    /// The value of [`client::URL_VARIABLE`].
    pub(crate) url: Option<OsString>,
    /// The value of [`client::TOKEN_VARIABLE`].
    pub(crate) token: Option<OsString>,
    /// The value of [`client::TOKEN_FILE_VARIABLE`].
    pub(crate) token_file: Option<OsString>,
}

/// Returns the server that the card commands call, and the token that they call with, as `variables` and the credentials file at `credentials` say. Where they name the file of a turn's token, a turn runs the command, and no other token is looked at, so that nothing that a turn sends is sent as a person's.
///
/// # Errors
///
/// As [`client::found_for_a_turn`] and [`client::found`] say.
pub(crate) fn server(
    variables: Variables,
    credentials: Option<&Path>,
) -> Result<Server, Box<Stop>> {
    let Variables {
        url,
        token,
        token_file,
    } = variables;
    match token_file.filter(|file| !file.is_empty()) {
        Some(file) => client::found_for_a_turn(url, &file.to_string_lossy(), of_a_turn(&file)),
        None => client::found(url, token, || filed(credentials)),
    }
}

/// Returns the token that the file at `path` holds, with no line's end after it, or why it was not read, in a sentence that holds nothing of the file. Who else may read the file is for what runs the turn, which wrote it.
fn of_a_turn(path: &OsStr) -> Result<String, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{error}."))?;
    Ok(text.strip_suffix('\n').unwrap_or(&text).to_owned())
}

/// Returns where the program looks for the credentials file: `credentials.toml` in the folder `firstorder` of the person's folder of settings, else of `.config` in their own; none where `homes` names neither.
pub(crate) fn place(homes: &Homes) -> Option<PathBuf> {
    let under_home = || homes.home.as_ref().map(|home| home.join(".config"));
    let folder = homes.config.clone().or_else(under_home)?;
    Some(folder.join("firstorder").join("credentials.toml"))
}

/// Returns the credentials file at `path`, as the program finds it: missing, open to others than its owner and so not read, not read, with whether anything can be reached there, read whole, or read in its first credentials alone. This is the one reading of the file: a card command takes the first credentials of what it answers, and `up` all of them.
pub(crate) fn filed(path: Option<&Path>) -> Filed {
    let Some(path) = path else {
        return Filed::Missing(None);
    };
    let shown = path.display().to_string();
    let mode = match fs::metadata(path) {
        Ok(metadata) => metadata.permissions().mode(),
        Err(error) if error.kind() == ErrorKind::NotFound => return Filed::Missing(Some(shown)),
        Err(error) => {
            // A link that cannot be followed stands there all the same, and may be moved away.
            let reach = match fs::symlink_metadata(path) {
                Ok(_) => Reach::Reached,
                Err(_) => Reach::Barred,
            };
            return Filed::Unread {
                path: reach(shown),
                why: format!("{error}."),
            };
        }
    };
    if mode & 0o077 != 0 {
        return Filed::Open(shown);
    }
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            return Filed::Unread {
                path: Reach::Reached(shown),
                why: format!("{error}."),
            };
        }
    };
    if let Ok(credentials) = toml::from_str::<CredentialsFile>(&text) {
        return Filed::Read {
            path: shown,
            credentials,
        };
    }
    match toml::from_str::<Credentials>(&text) {
        Ok(first) => Filed::FirstAlone { path: shown, first },
        Err(_) => Filed::Unread {
            path: Reach::Reached(shown),
            why: "it holds no `url` and `token`, as `up` writes them.".to_owned(),
        },
    }
}

/// The keys of the card commands, made of the system's randomness.
pub(crate) struct Fresh;

impl cli::Keys for Fresh {
    fn fresh(&self) -> Result<CommandKey, Box<Refused>> {
        let text: String = random::<16>()?
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 0x0f])
            .filter_map(|half| char::from_digit(u32::from(half), 16))
            .collect();
        text.parse::<CommandKey>().map_err(|refusal| {
            Refused::bug(&format!(
                "A key drawn at random did not read as a key: {refusal}"
            ))
        })
    }
}

#[cfg(test)]
mod tests;
