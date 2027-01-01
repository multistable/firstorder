// SPDX-License-Identifier: Apache-2.0
//! The engine that `serve` runs, beside its endpoints or alone, for every organisation of its database: its value, which holds the cell's side of the board's store and of the flow's, and what gives its parts in one organisation, the key that signs its work orders among them. It takes no policy: each advance reads the one in force.

use std::sync::Arc;

use board_infrastructure::{PostgresCell, PostgresStore};
use flow_application::{CellParts, EngineParts, Failure};
use landing_application::Landing;
use pg::Database;
use wire::access::OrganisationId;

use super::signing::Keys;
use crate::machine::drawn;

/// The engine's value that the program runs: its use cases on the program's database.
pub(super) type Engine = CellParts<PostgresCell, flow_infrastructure::PostgresCell, Organisations>;

/// What gives the engine's parts in one organisation: the program's database, to bind each organisation's stores on, and landing and the engine's key, which every organisation's parts share.
pub(super) struct Organisations {
    /// The database, bound to no organisation.
    database: Database,
    /// Landing, over the forge that the program built.
    landing: Arc<Landing>,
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
            // No line of the program names its app at the forge yet, and no endpoint keeps a consent.
            exchange: None,
            signatures: self.signatures.clone(),
            organisation: organisation.clone(),
            actor,
        })
    }
}

/// Returns the engine's value on `database`, which is bound to no organisation, reading the cards' pulls through `landing` and signing its work orders by `signatures`. It asks the database nothing.
pub(super) fn engine(database: &Database, landing: Landing, signatures: Keys) -> Engine {
    CellParts {
        board: PostgresCell::new(database.clone()),
        flow: flow_infrastructure::PostgresCell::new(database.clone()),
        organisations: Organisations {
            database: database.clone(),
            landing: Arc::new(landing),
            signatures,
        },
    }
}
