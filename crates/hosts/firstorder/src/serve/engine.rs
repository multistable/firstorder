// SPDX-License-Identifier: Apache-2.0
//! The engine that `serve` runs beside its endpoints: its value, which holds the program's stores and the platform's actor. It takes no policy: each advance reads the one in force.

use board_infrastructure::PostgresStore;
use cli::Refused;
use flow_application::EngineParts;
use landing_application::Landing;
use pg::{Address, Bound};

use super::first_token::drawn;
use crate::refusals::unstored;

/// The engine's value that the program runs: its use cases on the program's database.
pub(super) type Engine = EngineParts<
    PostgresStore,
    flow_infrastructure::PostgresStore,
    access_infrastructure::PostgresStore,
>;

/// Returns the engine's value of the stores `board` and `access`, and of the flow's on `database`, reading the cards' pulls through `landing`: the platform's actor, which it asks the board's use case for once, kept with an id drawn at random where access keeps none. It reads no policy: each advance reads the one in force.
///
/// # Errors
///
/// `busy` where a lock or a connection was not given in time, `away` where the database is not reached, and `bug` where randomness is not given, or a store fails otherwise.
pub(super) async fn engine(
    board: PostgresStore,
    access: access_infrastructure::PostgresStore,
    database: &Bound,
    address: &Address,
    landing: Landing,
) -> Result<Engine, Box<Refused>> {
    let actor = board_application::platform(&board, &access, drawn()?)
        .await
        .map_err(|failure| {
            unstored(
                failure,
                address,
                "The platform's actor's keeping",
                super::COMMAND,
            )
        })?;
    Ok(EngineParts {
        board,
        flow: flow_infrastructure::PostgresStore::new(database.clone()),
        access,
        landing,
        actor,
    })
}
