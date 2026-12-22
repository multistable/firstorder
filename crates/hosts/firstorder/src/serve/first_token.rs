// SPDX-License-Identifier: Apache-2.0
//! The first token, where `serve` is asked for one: drawn at random and written to its new file first, then kept for the first owner by the board's use case where no owner holds a live one. The file is removed where nothing was kept, and left where it is not known whether the token was kept, so that a token is never kept that nobody was given.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::net::SocketAddr;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::str::FromStr;

use access_application::{First, Token, TokenKind};
use board_application::{Store, Unkept};
use cli::Unserved;
use pg::Address;
use wire::board::ActorId;
use wire::policy::People;
use wire::{Code, Credentials, Refusal};

use crate::refusals::{bug, told, unstored, usage};

#[cfg(test)]
mod tests;

/// Writes a first token to `file`, a new file readable by the user that it belongs to alone, with the server's address, `listened`; then keeps it for the first owner of `people` in `board`'s unit and `access`'s store, where no owner holds a live one. The file stays where the token was kept, and is removed where an owner holds one, which is no refusal. The database is named by `address` in what it says.
///
/// # Errors
///
/// `usage` where `file` exists or cannot be made, or its folder cannot be synced, nothing then being kept, or where the policy names no owner; `busy` where a lock or a connection was not given in time; `away` where the database is not reached, or went as the unit was being kept; `bug` where randomness is not given, or the store fails otherwise. The file is removed where nothing was kept, and left where the database went as the unit was being kept, as the refusal says.
pub(super) async fn given<S, A>(
    board: &S,
    access: &A,
    people: &People,
    listened: SocketAddr,
    file: &Path,
    address: &Address,
) -> Result<(), Box<Unserved>>
where
    S: Store,
    A: access_application::Store<Unit = S::Unit>,
{
    let token = Token::made(TokenKind::Laptop, &random()?);
    let id = drawn()?;
    let credentials = Credentials {
        url: format!("http://{listened}"),
        token: token.written().to_owned(),
    };
    written(file, &credentials)?;
    match board_application::first_token(board, access, people, id, &token).await {
        Ok(First::Kept(_)) => Ok(()),
        Ok(First::Held) => removed(file),
        Ok(First::NoOwner) => {
            removed(file)?;
            Err(usage(
                "The policy names no owner, whom the first token is for.",
                "Name an owner in the policy's `people.toml`, or run `serve` without `--first-token`.",
            ))
        }
        Err(Unkept::Failed(failure)) => {
            removed(file)?;
            Err(unstored(
                failure,
                address,
                "The first token's keeping",
                super::COMMAND,
            ))
        }
        Err(Unkept::Unknown) => Err(unknown(file, address)),
    }
}

/// The refusal `away` where the database at `address` went as the first token's unit was being kept: whether the token was kept is not known, and `file`, which holds it, is left, since a token that is kept and that nobody holds would keep any other first token out until it ends.
fn unknown(file: &Path, address: &Address) -> Box<Unserved> {
    let shown = file.display();
    let unknown = Unserved {
        refusal: Refusal::new(
            Code::Away,
            &format!(
                "The database at `{address}` went as the first token was being kept, so it is not known whether it was kept, and the file `{shown}` that holds it is left."
            ),
        ),
        fix: format!(
            "Use the token in `{shown}`: where it is refused, remove the file and run `serve --first-token` again."
        ),
    };
    told(unknown, [("database", address.to_string())])
}

/// Removes `file`, whose token was not kept.
///
/// # Errors
///
/// `bug` where it is not removed.
fn removed(file: &Path) -> Result<(), Box<Unserved>> {
    fs::remove_file(file).map_err(|error| {
        bug(&format!(
            "The file `{}` holds a token that was not kept, and was not removed: {error}.",
            file.display()
        ))
    })
}

/// Returns an actor's id drawn at random.
///
/// # Errors
///
/// `bug` where the system gives no random bytes.
pub(super) fn drawn() -> Result<ActorId, Box<Unserved>> {
    ActorId::from_str(
        &uuid::Builder::from_random_bytes(random()?)
            .into_uuid()
            .to_string(),
    )
    .map_err(|_| bug("A random id did not read as an actor's."))
}

/// Returns `N` bytes drawn at random by the system.
///
/// # Errors
///
/// `bug` where the system gives none.
fn random<const N: usize>() -> Result<[u8; N], Box<Unserved>> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes)
        .map_err(|error| bug(&format!("The system gave no random bytes: {error}.")))?;
    Ok(bytes)
}

/// Returns the folder that holds `file`: its parent, or the working folder where the path names none.
fn folder(file: &Path) -> &Path {
    match file.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        Some(_) | None => Path::new("."),
    }
}

/// Writes `credentials` to `file`, which it makes, readable and writable by the user that it belongs to alone, then syncs the file, its text and its mode, and then the folder that holds it, so that the file's entry is on the disk before the token's unit begins: a machine that stops after the unit was kept still holds the file.
///
/// # Errors
///
/// `usage` where `file` exists or cannot be made, or where its folder cannot be opened or synced, as a folder that this user may write in and not read, the file then being removed; `bug` where it was made and not written, and it is then removed.
fn written(file: &Path, credentials: &Credentials) -> Result<(), Box<Unserved>> {
    let shown = file.display();
    let text = toml::to_string(credentials)
        .map_err(|error| bug(&format!("The credentials did not write as TOML: {error}.")))?;
    let mut made = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(file)
        .map_err(|error| {
            if error.kind() == ErrorKind::AlreadyExists {
                return usage(
                    &format!("The file `{shown}` exists already, and the first token goes to a new file alone. An earlier `serve` may have written a first token there and kept it, and its answer been lost."),
                    "Run `serve` without `--first-token`, and call it with the token in that file where it holds one; or give `--first-token` a file that does not exist.",
                );
            }
            usage(
                &format!("The file `{shown}` cannot be made: {error}."),
                "Give `--first-token` a new file in a folder that exists and that this user may write in.",
            )
        })?;
    made.write_all(text.as_bytes())
        .and_then(|()| made.sync_all())
        .map_err(|error| {
            let _ = fs::remove_file(file);
            bug(&format!(
                "The first token was not written to `{shown}`: {error}."
            ))
        })?;
    let folder = folder(file);
    File::open(folder)
        .and_then(|opened| opened.sync_all())
        .map_err(|error| {
            let _ = fs::remove_file(file);
            usage(
                &format!(
                    "The first token was written to `{shown}`, and its folder, `{}`, could not be synced: {error}. The file is removed, and no token is kept.",
                    folder.display()
                ),
                "Give `--first-token` a new file in a folder that this user may read and write in.",
            )
        })
}
