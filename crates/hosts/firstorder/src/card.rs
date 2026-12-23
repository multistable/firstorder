// SPDX-License-Identifier: Apache-2.0
//! What the card commands take from the machine: the credentials file, where the program looks for it, read only where its owner alone may read it; and the keys, made of the system's randomness.

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use client::{Filed, Stop};
use wire::board::CommandKey;
use wire::{Code, Credentials, Refusal};

/// Returns where the program looks for the credentials file: `credentials.toml` in the folder `firstorder` of `config`, the value of `XDG_CONFIG_HOME`, else of `.config` in `home`, the value of `HOME`; none where neither is set. A relative `XDG_CONFIG_HOME` is read as unset, as the specification of the base folders says.
pub(crate) fn place(config: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    let config = config
        .map(PathBuf::from)
        .filter(|config| config.is_absolute());
    let home = home.filter(|home| !home.is_empty()).map(PathBuf::from);
    let folder = config.or_else(|| home.map(|home| home.join(".config")))?;
    Some(folder.join("firstorder").join("credentials.toml"))
}

/// Returns the credentials file at `path`, as the program finds it: missing, open to others than its owner and so not read, not read, or read.
pub(crate) fn filed(path: Option<&Path>) -> Filed {
    let Some(path) = path else {
        return Filed::Missing(None);
    };
    let shown = path.display().to_string();
    let mode = match fs::metadata(path) {
        Ok(metadata) => metadata.permissions().mode(),
        Err(error) if error.kind() == ErrorKind::NotFound => return Filed::Missing(Some(shown)),
        Err(error) => {
            return Filed::Unread {
                path: shown,
                why: format!("{error}."),
            };
        }
    };
    if mode & 0o077 != 0 {
        return Filed::Open(shown);
    }
    let read = fs::read_to_string(path)
        .map_err(|error| format!("{error}."))
        .and_then(|text| {
            toml::from_str::<Credentials>(&text).map_err(|_| {
                "it holds no `url` and `token`, as `serve --first-token` writes them.".to_owned()
            })
        });
    match read {
        Ok(credentials) => Filed::Read {
            path: shown,
            credentials,
        },
        Err(why) => Filed::Unread { path: shown, why },
    }
}

/// The keys of the card commands, made of the system's randomness.
pub(crate) struct Fresh;

impl cli::Keys for Fresh {
    fn fresh(&self) -> Result<CommandKey, Box<Stop>> {
        let mut bytes = [0_u8; 16];
        let made = getrandom::fill(&mut bytes).map_err(|error| {
            format!("The system gave no random bytes for a command's key: {error}.")
        });
        let made = made.and_then(|()| {
            let text: String = bytes
                .iter()
                .flat_map(|byte| [byte >> 4, byte & 0x0f])
                .filter_map(|half| char::from_digit(u32::from(half), 16))
                .collect();
            text.parse::<CommandKey>()
                .map_err(|refusal| refusal.to_string())
        });
        made.map_err(|message| {
            Box::new(Stop {
                refusal: Box::new(Refusal::new(Code::Bug, &message)),
                fix: Some("Run the line again.".to_owned()),
            })
        })
    }
}

#[cfg(test)]
mod tests;
