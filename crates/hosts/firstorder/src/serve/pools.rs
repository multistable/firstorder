// SPDX-License-Identifier: Apache-2.0
//! What the calls of a pool's runner (of a pool) run on in the program that serves them: the stores of the organisation that a request names, and what a `claim` that waits takes of the program, its clock, its stop and its random bytes.

use std::time::Duration;

use flow_application::{Means, PoolParts, Waited};
use flow_infrastructure::PostgresPools;
use pg::Database;
use tokio::sync::watch;
use wire::access::OrganisationId;

use crate::machine::random;

/// The calls of one organisation's pools, as the program runs them.
pub(super) type Calls = PoolParts<
    access_infrastructure::PostgresStore,
    board_infrastructure::PostgresStore,
    PostgresPools,
    Running,
>;

/// The program that a `claim` waits in.
#[derive(Clone)]
pub(super) struct Running {
    /// What ends as the program's stop begins: its sender is dropped then, and nothing is ever sent.
    stop: watch::Receiver<()>,
}

impl Means for Running {
    async fn second(&self) -> Waited {
        let mut stop = self.stop.clone();
        tokio::select! {
            // The stop is read first, so that one that comes with the second is the same answer at every run.
            biased;
            _ = stop.changed() => Waited::Stopping,
            () = tokio::time::sleep(Duration::from_secs(1)) => Waited::Second,
        }
    }

    fn drawn(&self) -> Option<[u8; 32]> {
        random().ok()
    }
}

/// Returns what makes the calls of an organisation's pools, on `database` bound to that organisation, as the endpoints ask it for each request, in a program whose stop begins as the sender of `stop` is dropped. It takes a clone of the pool and asks the database nothing.
pub(super) fn calls(
    database: Database,
    stop: watch::Receiver<()>,
) -> impl Fn(&OrganisationId) -> Calls + Clone + Send + Sync + 'static {
    move |organisation| {
        let bound = access_infrastructure::bound(database.clone(), organisation);
        PoolParts {
            organisation: organisation.clone(),
            access: access_infrastructure::PostgresStore::new(bound.clone()),
            board: board_infrastructure::PostgresStore::new(bound.clone()),
            pools: PostgresPools::new(bound),
            means: Running { stop: stop.clone() },
        }
    }
}
