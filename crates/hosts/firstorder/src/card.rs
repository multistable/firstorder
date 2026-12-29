// SPDX-License-Identifier: Apache-2.0
//! What the card commands take from the machine: the credentials file, where the program looks for it, read only where its owner alone may read it; and the keys, made of the system's randomness.

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use cli::Refused;
use client::{Filed, Reach};
use wire::board::CommandKey;
use wire::{Credentials, CredentialsFile};

use crate::machine::{Homes, random};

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
