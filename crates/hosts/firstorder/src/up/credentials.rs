// SPDX-License-Identifier: Apache-2.0
//! The credential that `up` leaves its admin: a token of this database, first in the user's credentials file with the server's address, before every other entry that has not ended, each kept by its address and its token. The file is read, and written whole, under a lock on its folder, so that of two runs at once neither loses what the other wrote. A token's text goes to the file alone, and no refusal holds anything of the file.

use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Write};
use std::iter;
use std::net::SocketAddr;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;
use std::slice;

use access_application::{Email, First, Found, Token, TokenType, When};
use board_application::{Failure, Store, Unkept};
use cli::{Refused, UP};
use client::{Filed, quoted};
use pg::Address;
use serde_json::Value;
use wire::{Credentials, CredentialsFile};

use crate::card::filed;
use crate::database::local_id;
use crate::machine::{drawn, random};
use crate::refusals::unstored;

#[cfg(test)]
mod tests;

/// The fix where the credentials file's folder is what keeps `up` from it.
const FOLDER: &str =
    "Make its folder one that this user may read and write in, and run `up` again.";

/// The credentials file, which no other `up` reads or writes while this stands, since its folder is locked.
pub(super) struct Locked<'a> {
    /// Its place.
    path: &'a Path,
    /// Its folder, whose lock goes with this handle.
    folder: File,
    /// The credentials that it held, the first first.
    held: Vec<Credentials>,
}

/// What a credentials file holds, as one database knows its tokens.
#[derive(Default)]
pub(super) struct Known {
    /// The credentials whose token the database keeps, live, for the admin who runs `up`.
    live: Option<Credentials>,
    /// The last credentials whose token the database kept, and which has ended.
    ended: Option<Credentials>,
    /// Every other whose token has not ended there, in the file's order.
    others: Vec<Credentials>,
}

impl Known {
    /// Returns the port where the database was last served, which its own credentials' address holds; or 0, for one that the system chooses, where the file holds none of its.
    pub(super) fn port(&self) -> u16 {
        let own = self.live.as_ref().or(self.ended.as_ref());
        own.and_then(|credentials| credentials.url.strip_prefix("http://"))
            .and_then(|address| address.parse::<SocketAddr>().ok())
            .map_or(0, |address| address.port())
    }
}

/// Returns `place`, the credentials file's, once what it holds reads, or where it holds no file yet, so that a file which `up` cannot use is refused before anything is made.
///
/// # Errors
///
/// `usage` where there is no place, and as [`read`] refuses.
pub(super) fn placed(place: Option<&Path>) -> Result<&Path, Box<Refused>> {
    let path = place.ok_or_else(|| {
        Refused::usage(
            "There is no place for your credentials file: neither `XDG_CONFIG_HOME` nor `HOME` names a folder.",
            "Set `HOME` to your own folder.",
        )
    })?;
    read(path).map(|_| path)
}

/// Reads the credentials that the file at `path` holds, the first first; none where there is no file.
///
/// # Errors
///
/// `usage` where others than its owner may read or write it, and where it cannot be reached or read, or is no credentials file.
fn read(path: &Path) -> Result<Vec<Credentials>, Box<Refused>> {
    let shown = path.display().to_string();
    let away = "Move it away, and run `up` again.".to_owned();
    let (why, fix) = match filed(Some(path)) {
        Filed::Missing(_) => return Ok(Vec::new()),
        Filed::Open(_) => (
            "others than its owner may read or write it.".to_owned(),
            format!(
                "Let its owner alone read and write it, as `chmod 600 {}`, or move it away where others may have read it, so that `up` keeps another token, and run `up` again.",
                quoted(&shown)
            ),
        ),
        // Nothing can be moved from a path that cannot be reached: its folder is what is amiss.
        Filed::Unread { path: _, why } if path.symlink_metadata().is_err() => {
            (why, FOLDER.to_owned())
        }
        Filed::Unread { path: _, why } => (why, away),
        Filed::Read {
            path: _,
            credentials: _,
        } => {
            let text = fs::read_to_string(path).unwrap_or_default();
            if let Ok(CredentialsFile { first, others }) = toml::from_str(&text) {
                return Ok(iter::once(first).chain(others).collect());
            }
            (
                "one of its `others` is no `url` and `token`.".to_owned(),
                away,
            )
        }
    };
    let message = format!("The credentials file at `{shown}` is not read: {why}");
    Err(Refused::usage(&message, &fix).told([("path", Value::from(shown))]))
}

/// Locks the folder of the credentials file at `path`, which it makes, this user's alone, where it is missing, and reads the file. Where another `up` holds the lock it waits, for as long as that one takes to keep a token.
///
/// # Errors
///
/// `usage` where the folder cannot be made, read or locked, and as [`read`] refuses.
pub(super) fn locked(path: &Path) -> Result<Locked<'_>, Box<Refused>> {
    let place = path.parent().unwrap_or(path);
    let folder = DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(place)
        .and_then(|()| File::open(place))
        .and_then(|folder| folder.lock().map(|()| folder))
        .map_err(|error| unwritten(path, &error))?;
    let held = read(path)?;
    Ok(Locked { path, folder, held })
}

impl Locked<'_> {
    /// Asks `access`, one database's store, of each token that the file holds, and returns the file's credentials as it knows them, `person` being the admin who runs `up`.
    ///
    /// # Errors
    ///
    /// The store's failure, as each of its calls says.
    pub(super) async fn known<A: access_application::Store>(
        &self,
        access: &A,
        person: &Email,
    ) -> Result<Known, access_application::Failure> {
        let actors = access.actors(slice::from_ref(person)).await?;
        let admin = actors.get(person);
        let mut known = Known::default();
        for credentials in self.held.iter().cloned() {
            let found = match Token::read(&credentials.token) {
                Ok(token) => access.token(&token.hash()).await?,
                Err(_) => Found::NotKept,
            };
            match found {
                Found::Live { actor, r#type: _ }
                    if known.live.is_none() && admin == Some(&actor) =>
                {
                    known.live = Some(credentials);
                }
                Found::Ended => known.ended = Some(credentials),
                Found::Live {
                    actor: _,
                    r#type: _,
                }
                | Found::NotKept => known.others.push(credentials),
            }
        }
        Ok(known)
    }

    /// Writes `file` whole over the credentials file, in one step, so that a run which ends at any moment leaves one or the other: it is written to a file beside, its user's alone, which is synced and then takes the credentials file's name.
    ///
    /// # Errors
    ///
    /// `usage` where it cannot be written, the credentials file being as it was, but where its folder alone was not synced.
    fn write(&self, file: &CredentialsFile) -> Result<(), Box<Refused>> {
        let text = toml::to_string(file).map_err(|error| {
            Refused::bug(&format!("The credentials did not write as TOML: {error}."))
        })?;
        let beside = self.path.with_extension("toml.part");
        // A run that was killed may have left one, which nobody else writes under the lock.
        let _ = fs::remove_file(&beside);
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&beside)
            .and_then(|mut made| {
                made.write_all(text.as_bytes())?;
                made.sync_all()?;
                fs::rename(&beside, self.path)?;
                self.folder.sync_all()
            })
            .map_err(|error| {
                let _ = fs::remove_file(&beside);
                unwritten(self.path, &error)
            })
    }
}

/// Leaves in `file` the credentials of the server at `listened` first, for `person`, the admin who runs `up`: with the live token that `known` holds, or, where it holds none, with one drawn at random, which is written to the file and then kept in `board`'s unit and `access`'s store, whether or not they hold another. An ended token leaves the file, and the others stay, each with its address and its token, in their order. The database is named by `address` in what it says.
///
/// # Errors
///
/// `usage` where the file cannot be written, no token then being kept; and `busy`, `away` or `bug` where the store kept none, or it is not known whether it did, the file then being left with the token: the next `up` finds it kept, or keeps another.
pub(super) async fn kept<S, A>(
    file: &Locked<'_>,
    known: Known,
    board: &S,
    access: &A,
    person: &Email,
    listened: SocketAddr,
    address: &Address,
) -> Result<(), Box<Refused>>
where
    S: Store,
    A: access_application::Store<Unit = S::Unit>,
{
    let url = format!("http://{listened}");
    let others = known.others;
    if let Some(Credentials { url: _, token }) = known.live {
        let first = Credentials { url, token };
        return file.write(&CredentialsFile { first, others });
    }
    let made = Token::made(TokenType::Laptop, &local_id()?, &random()?);
    let id = drawn()?;
    let token = made.written().to_owned();
    let first = Credentials { url, token };
    file.write(&CredentialsFile { first, others })?;
    let admin = slice::from_ref(person);
    let unkept = |failure| unstored(failure, address, "The keeping of your token", UP.words);
    match board_application::first_token(board, access, admin, When::Always, id, &made).await {
        Ok(First::Kept(_)) => Ok(()),
        Ok(First::Held | First::NoOwner) => Err(unkept(Failure::Misused(
            "None was kept, though one was asked for whatever else is held.",
        ))),
        Err(Unkept::Failed(failure)) => Err(unkept(failure)),
        Err(Unkept::Unknown) => Err(unkept(Failure::Lost)),
    }
}

/// The refusal `usage` of the credentials file at `path`, which could not be written, or whose folder could not be made, read or locked, as `error` says.
fn unwritten(path: &Path, error: &io::Error) -> Box<Refused> {
    let shown = path.display().to_string();
    Refused::usage(
        &format!("The credentials file at `{shown}` cannot be written: {error}."),
        FOLDER,
    )
    .told([("path", Value::from(shown))])
}
