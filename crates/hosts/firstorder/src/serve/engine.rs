// SPDX-License-Identifier: Apache-2.0
//! The engine that `serve` runs, beside its endpoints or alone, for every organisation of its database: its value, which holds the cell's side of the board's store and of the flow's, and what gives its parts in one organisation, the key that signs its work orders and the exchange (of a code) for the forge's app among them. With it is what it asks outside, built over the program's forge, as [`asked`] says. It takes no policy: each advance reads the one in force.

mod app;

use std::sync::Arc;

use board_infrastructure::{PostgresCell, PostgresStore};
use cli::{AppGiven, Refused};
use flow_application::{CellParts, EngineParts, Failure};
use landing_application::{AppExchange, Landing};
use pg::Database;
use wire::access::OrganisationId;

use super::signing::Keys;
use crate::machine::drawn;
use crate::read::OnGitHub;

/// The engine's value that the program runs: its use cases on the program's database.
pub(super) type Engine = CellParts<PostgresCell, flow_infrastructure::PostgresCell, Organisations>;

/// What gives the engine's parts in one organisation: the program's database, to bind each organisation's stores on, and landing, the exchange (of a code) and the engine's key, which every organisation's parts share.
pub(super) struct Organisations {
    /// The database, bound to no organisation.
    database: Database,
    /// Landing, over the forge that the program built.
    landing: Arc<Landing>,
    /// The exchange (of a code) for the forge's app; none where the program is told of no app.
    exchange: Option<Arc<AppExchange>>,
    /// The engine's own key, which signs the work order of each attempt that it offers.
    signatures: Keys,
}

impl flow_application::Organisations for Organisations {
    type Parts = EngineParts<
        PostgresStore,
        flow_infrastructure::PostgresStore,
        flow_infrastructure::PostgresAttempts,
        flow_infrastructure::PostgresEffects,
        access_infrastructure::PostgresStore,
        Keys,
    >;

    /// The stores are bound to `organisation` on a clone of the pool; the platform's actor is asked of the board's use case, in a unit of its own, and kept with an id drawn at random where access keeps none.
    async fn parts(&self, organisation: &OrganisationId) -> Result<Self::Parts, Failure> {
        let bound = access_infrastructure::bound(self.database.clone(), organisation);
        let board = PostgresStore::new(bound.clone());
        let access = access_infrastructure::PostgresStore::new(bound.clone());
        let id = drawn().map_err(|_| Failure::NoActor)?;
        let actor = board_application::platform(&board, &access, id)
            .await
            .map_err(Failure::Board)?;
        Ok(EngineParts {
            board,
            flow: flow_infrastructure::PostgresStore::new(bound.clone()),
            attempts: flow_infrastructure::PostgresAttempts::new(bound.clone()),
            effects: flow_infrastructure::PostgresEffects::new(bound),
            access,
            landing: Arc::clone(&self.landing),
            // No endpoint keeps a consent yet, so that none asks by it.
            exchange: self.exchange.clone(),
            signatures: self.signatures.clone(),
            organisation: organisation.clone(),
            actor,
        })
    }
}

/// Returns what the engine asks outside, over `forge`: landing, and the exchange (of a code) for the app that `app` names, where a line names one. It asks the forge nothing.
///
/// # Errors
///
/// What [`OnGitHub::forge`] refuses, and then what [`app::read`] and [`OnGitHub::exchange`] do.
pub(super) fn asked(
    forge: &OnGitHub<'_>,
    app: Option<&AppGiven>,
) -> Result<(Landing, Option<AppExchange>), Box<Refused>> {
    let landing = Landing::new(forge.forge()?);
    let exchange = app.map(|app| {
        let (client, secret) = app::read(app)?;
        forge.exchange(client, secret).map(AppExchange::new)
    });
    Ok((landing, exchange.transpose()?))
}

/// Returns the engine's value on `database`, which is bound to no organisation, reading the cards' pulls through `landing`, asking whose an installation is by `exchange`, where there is one, and signing its work orders by `signatures`. It asks the database nothing.
pub(super) fn engine(
    database: &Database,
    landing: Landing,
    exchange: Option<AppExchange>,
    signatures: Keys,
) -> Engine {
    CellParts {
        board: PostgresCell::new(database.clone()),
        flow: flow_infrastructure::PostgresCell::new(database.clone()),
        organisations: Organisations {
            database: database.clone(),
            landing: Arc::new(landing),
            exchange: exchange.map(Arc::new),
            signatures,
        },
    }
}

#[cfg(test)]
mod tests;
