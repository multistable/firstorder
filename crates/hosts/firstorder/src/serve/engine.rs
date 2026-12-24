// SPDX-License-Identifier: Apache-2.0
//! The engine that `serve` runs beside its routes: its value, which holds the program's stores and the platform's actor, and the lines that it tells. It takes no policy: each advance reads the one in force.

use board_infrastructure::PostgresStore;
use cli::Unserved;
use flow_application::{EngineParts, read_code};
use flow_processes::Told;
use landing_application::Landing;
use pg::{Address, Database};
use wire::board::ActorId;

use super::first_token::drawn;
use crate::refusals::{unkept, unstored};

/// The engine's value that the program runs: its use cases on the program's database.
pub(super) type Engine = EngineParts<
    PostgresStore,
    flow_infrastructure::PostgresStore,
    access_infrastructure::PostgresStore,
>;

/// Returns the engine's value on `database`, reading the cards' pulls through `landing`: the platform's actor, which it asks access for once, in a unit of its own, kept with an id drawn at random where access keeps none. It reads no policy: each advance reads the one in force.
///
/// # Errors
///
/// `busy` where a lock or a connection was not given in time, `away` where the database is not reached, and `bug` where randomness is not given, or a store fails otherwise.
pub(super) async fn engine(
    database: &Database,
    address: &Address,
    landing: Landing,
) -> Result<Engine, Box<Unserved>> {
    let board = PostgresStore::new(database.clone());
    let access = access_infrastructure::PostgresStore::new(database.clone());
    let actor = platform(&board, &access, address).await?;
    Ok(EngineParts {
        board,
        flow: flow_infrastructure::PostgresStore::new(database.clone()),
        access,
        landing,
        actor,
    })
}

/// Returns the platform's actor, which access keeps, in a unit of its own: the one that it keeps already, or one of an id drawn at random.
///
/// # Errors
///
/// As [`engine`] fails.
async fn platform(
    board: &PostgresStore,
    access: &access_infrastructure::PostgresStore,
    address: &Address,
) -> Result<ActorId, Box<Unserved>> {
    let doing = "The platform's actor's keeping";
    let id = drawn()?;
    let unit = board_application::begin(board)
        .await
        .map_err(|failure| unstored(failure, address, doing, super::COMMAND))?;
    let (unit, actor) = access_application::Store::platform(access, unit, id)
        .await
        .map_err(|failure| unkept(failure, address, doing, super::COMMAND))?;
    board_application::finish(board, unit)
        .await
        .map_err(|failure| unstored(failure, address, doing, super::COMMAND))?;
    Ok(actor)
}

/// Returns the line that the program writes to its standard error of what the engine's loop told, where it writes one there: a failure, with its card where it has one, and its code, and nothing that the forge said. That the engine stands by is no line of standard error.
pub(super) fn line(told: &Told) -> Option<String> {
    match told {
        Told::StandsBy => None,
        Told::NotAdvanced { card, failure } => Some(format!(
            "The engine did not advance card {card}: {}.",
            failure.code()
        )),
        Told::Failed(failure) => Some(format!("The engine's beat failed: {}.", failure.code())),
        Told::NotRead { card, failed } => Some(format!(
            "The engine did not read the pulls of card {card}: {}.",
            read_code(*failed)
        )),
    }
}
