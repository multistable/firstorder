// SPDX-License-Identifier: Apache-2.0
//! The first token, where `serve` is asked for one: drawn at random, kept for the first owner in a unit of the board's store where no owner holds a live one, and written to its new file before the unit is kept, so that a token is never kept that nobody was given.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::net::SocketAddr;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::str::FromStr;

use access_application::{First, Token, TokenKind};
use board_infrastructure::PostgresStore;
use cli::Unserved;
use pg::Address;
use wire::Credentials;
use wire::board::ActorId;
use wire::policy::People;

use super::{bug, unkept, unstored, usage};

/// The stores that the first token is kept in: the board's, whose unit it is, and access's.
pub(super) struct Stores<'a> {
    /// The board's store, which begins and finishes the unit.
    pub(super) board: &'a PostgresStore,
    /// Access's store, which keeps the token in it.
    pub(super) access: &'a access_infrastructure::PostgresStore,
}

/// Keeps a first token for the first owner of `people` where no owner holds a live one, and writes it to `file`, a new file readable by its owner alone, with the server's address, `listened`; writes nothing where an owner holds one. The database is named by `address` in what it says.
///
/// # Errors
///
/// `usage` where the policy names no owner, or `file` exists or cannot be made; `away` where the database is not reached; `bug` where randomness is not given, or the store fails otherwise. Nothing is kept then, and no file is left.
pub(super) async fn given(
    stores: &Stores<'_>,
    people: &People,
    listened: SocketAddr,
    file: &Path,
    address: &Address,
) -> Result<(), Box<Unserved>> {
    let token = Token::made(TokenKind::Laptop, &random()?);
    let id = ActorId::from_str(
        &uuid::Builder::from_random_bytes(random()?)
            .into_uuid()
            .to_string(),
    )
    .map_err(|_| bug("A random id did not read as an actor's."))?;
    let unit = board_application::begin(stores.board)
        .await
        .map_err(|failure| unstored(failure, address, "The first token's unit"))?;
    let (unit, first) = access_application::first_token(stores.access, unit, people, id, &token)
        .await
        .map_err(|failure| unkept(failure, address, "The first token's keeping"))?;
    match first {
        First::Kept(_) => {}
        First::Held => return Ok(()),
        First::NoOwner => {
            return Err(usage(
                "The policy names no owner, whom the first token is for.",
                "Name an owner in the policy's `people.toml`, or run `serve` without `--first-token`.",
            ));
        }
    }
    let credentials = Credentials {
        url: format!("http://{listened}"),
        token: token.written().to_owned(),
    };
    written(file, &credentials)?;
    if let Err(failure) = board_application::finish(stores.board, unit).await {
        // Whether the unit was kept is not known where its connection went as it ended,
        // and a token that the file holds and the store does not signs nobody in.
        let _ = fs::remove_file(file);
        return Err(unstored(failure, address, "The first token's keeping"));
    }
    Ok(())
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

/// Writes `credentials` to `file`, which it makes, readable and writable by its owner alone.
///
/// # Errors
///
/// `usage` where `file` exists or cannot be made; `bug` where it was made and not written, and it is then removed.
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
                    &format!("The file `{shown}` exists already, and the first token goes to a new file alone."),
                    "Give `--first-token` a file that does not exist, or run `serve` without it.",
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
        })
}
