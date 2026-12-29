// SPDX-License-Identifier: Apache-2.0
//! The first token, where `serve` is asked for one: drawn at random and written to its new file first, then kept for the first owner by the board's use case where no owner holds a live one. The file is removed where nothing was kept, and left where it is not known whether the token was kept, so that a token is never kept that nobody was given.

use std::net::SocketAddr;
use std::path::Path;

use access_application::{First, When, owners};
use board_application::{Store, Unkept};
use cli::{Refused, SERVE};
use pg::Address;
use serde_json::Value;
use wire::Code;
use wire::policy::People;

use crate::credentials::{self, removed};
use crate::database::local_id;
use crate::machine::drawn;
use crate::refusals::unstored;

#[cfg(test)]
mod tests;

/// Writes a first token of the organisation that `serve` makes as it starts to `file`, a new file readable by the user that it belongs to alone, with the server's address, `listened`; then keeps it for the first owner of `people` in `board`'s unit and `access`'s store, where no owner holds a live one. The file stays where the token was kept, and is removed where an owner holds one, which is no refusal. The database is named by `address` in what it says.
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
) -> Result<(), Box<Refused>>
where
    S: Store,
    A: access_application::Store<Unit = S::Unit>,
{
    let (token, credentials) = credentials::made(&local_id()?, format!("http://{listened}"))?;
    let id = drawn()?;
    credentials::given(file, &credentials, || there(file))?;
    let owners = owners(people);
    match board_application::first_token(board, access, &owners, When::NoneIsLive, id, &token).await
    {
        Ok(First::Kept(_)) => Ok(()),
        Ok(First::Held) => removed(file),
        Ok(First::NoOwner) => {
            removed(file)?;
            Err(Refused::usage(
                "The policy names no owner, whom the first token is for.",
                &format!(
                    "Name an owner in the policy's `people.toml`, or run `{}` without `--first-token`.",
                    SERVE.words
                ),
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

/// The refusal `usage` of `file`, which exists already, as a run of `serve` whose answer was lost may have left it.
fn there(file: &Path) -> Box<Refused> {
    Refused::usage(
        &format!(
            "The file `{}` exists already, and the first token goes to a new file alone. An earlier `serve` may have written a first token there and kept it, and its answer been lost.",
            file.display()
        ),
        &format!(
            "Run `{}` without `--first-token`, and call it with the token in that file where it holds one; or give `--first-token` a file that does not exist.",
            SERVE.words
        ),
    )
}

/// The refusal `away` where the database at `address` went as the first token's unit was being kept: whether the token was kept is not known, and `file`, which holds it, is left, since a token that is kept and that nobody holds would keep out any other that `serve` is asked for, until it ends.
fn unknown(file: &Path, address: &Address) -> Box<Refused> {
    let shown = file.display();
    Refused::new(
        Code::Away,
        &format!(
            "The database at `{address}` went as the first token was being kept, so it is not known whether it was kept, and the file `{shown}` that holds it is left."
        ),
        &format!(
            "Use the token in `{shown}`: where it is refused, remove the file and run `{} --first-token` again.",
            SERVE.words
        ),
    )
    .told([("database", Value::from(address.to_string()))])
}
