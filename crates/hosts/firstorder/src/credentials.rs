// SPDX-License-Identifier: Apache-2.0
//! A first token's credentials, and the new file that they go to, in the one home of both acts: [`made`] draws the token, and [`written`] writes a file that is its user's alone. Each command that keeps a first token asks both, before the unit that keeps the token begins: one that takes `--first-token` asks the second by [`given`], for a file that must not exist, and `up` for a file beside the user's credentials file, whose name it then takes. A token's text goes to the file alone, and no refusal here holds anything of it.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use access_application::{Token, TokenType};
use cli::Refused;
use serde::Serialize;
use wire::Credentials;
use wire::access::OrganisationId;

use crate::machine::random;

/// Returns a token of `organisation`, drawn at random, a laptop's, with the credentials that call the server at `url` with it.
///
/// # Errors
///
/// `bug` where randomness is not given.
pub(crate) fn made(
    organisation: &OrganisationId,
    url: String,
) -> Result<(Token, Credentials), Box<Refused>> {
    let made = Token::made(TokenType::Laptop, organisation, &random()?);
    let token = made.written().to_owned();
    Ok((made, Credentials { url, token }))
}

/// Why [`written`] left no file, from a closed set.
#[derive(Debug)]
pub(crate) enum Unwritten {
    /// What the file was to hold did not write as TOML: the refusal `bug`.
    Text(Box<Refused>),
    /// The file was not made, as where one of its name is there already, which is left as it was.
    Unmade(io::Error),
    /// The file was made, and not written or not synced, and it is removed.
    Unfilled(io::Error),
}

/// Writes `held` as TOML to `file`, which it makes, readable and writable by the user that it belongs to alone, and syncs the file, its text and its mode; the entry in its folder is its caller's to sync.
///
/// # Errors
///
/// As [`Unwritten`] says, no file of its making then being left.
pub(crate) fn written(file: &Path, held: &impl Serialize) -> Result<(), Unwritten> {
    let text = toml::to_string(held).map_err(|error| {
        Unwritten::Text(Refused::bug(&format!(
            "The credentials did not write as TOML: {error}."
        )))
    })?;
    let mut made = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(file)
        .map_err(Unwritten::Unmade)?;
    made.write_all(text.as_bytes())
        .and_then(|()| made.sync_all())
        .map_err(|error| {
            let _ = fs::remove_file(file);
            Unwritten::Unfilled(error)
        })
}

/// Writes `credentials` to `file`, the new file of `--first-token`, by [`written`], and then syncs the folder that holds it, so that the file's entry is on the disk before the token's unit begins: a machine that stops after the unit was kept still holds the file. Where the file exists already, `there` is the refusal, since each command alone knows what a run of its own may have left in it.
///
/// # Errors
///
/// `there` where `file` exists; `usage` where it cannot be made, or where its folder cannot be opened or synced, as a folder that this user may write in and not read, the file then being removed; `bug` where it was made and not written, and it is then removed.
pub(crate) fn given(
    file: &Path,
    credentials: &Credentials,
    there: impl FnOnce() -> Box<Refused>,
) -> Result<(), Box<Refused>> {
    let shown = file.display();
    written(file, credentials).map_err(|unwritten| match unwritten {
        Unwritten::Text(refused) => refused,
        Unwritten::Unmade(error) if error.kind() == ErrorKind::AlreadyExists => there(),
        Unwritten::Unmade(error) => Refused::usage(
            &format!("The file `{shown}` cannot be made: {error}."),
            "Give `--first-token` a new file in a folder that exists and that this user may write in.",
        ),
        Unwritten::Unfilled(error) => Refused::bug(&format!(
            "The first token was not written to `{shown}`: {error}."
        )),
    })?;
    let folder = folder(file);
    File::open(folder)
        .and_then(|opened| opened.sync_all())
        .map_err(|error| {
            let _ = fs::remove_file(file);
            Refused::usage(
                &format!(
                    "The first token was written to `{shown}`, and its folder, `{}`, could not be synced: {error}. The file is removed, and no token is kept.",
                    folder.display()
                ),
                "Give `--first-token` a new file in a folder that this user may read and write in.",
            )
        })
}

/// Removes `file`, whose token was not kept.
///
/// # Errors
///
/// `bug` where it is not removed.
pub(crate) fn removed(file: &Path) -> Result<(), Box<Refused>> {
    fs::remove_file(file).map_err(|error| {
        Refused::bug(&format!(
            "The file `{}` holds a token that was not kept, and was not removed: {error}.",
            file.display()
        ))
    })
}

/// Returns the folder that holds `file`: its parent, or the working folder where the path names none.
fn folder(file: &Path) -> &Path {
    match file.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        Some(_) | None => Path::new("."),
    }
}
