// SPDX-License-Identifier: Apache-2.0
//! What the making of a pool and the calls of its runner (of a pool) run on in the program that serves them: the stores of the organisation that a request names; what a `claim` that waits takes of the program, its clock and its stop; the random bytes of a pool's token; the keys that sign its attempt tokens; and the issuers whose word is taken for which program calls it, as a line of `serve` names them, read before the program listens or connects.

use std::time::Duration;

use access_application::IssuerName;
use access_infrastructure::ClusterIssuers;
use cli::{POOL_ISSUER_NAME, Refused};
use flow_application::{Means, PoolParts, Waited};
use flow_infrastructure::PostgresPools;
use pg::Bound;
use tokio::sync::watch;
use wire::access::OrganisationId;

use super::sign_in::{no_issuer, unbuilt};
use super::signing::Keys;
use crate::machine::random;

/// The calls of one organisation's pools, as the program runs them.
pub(super) type Calls = PoolParts<
    access_infrastructure::PostgresStore,
    board_infrastructure::PostgresStore,
    PostgresPools,
    Running,
    Keys,
    ClusterIssuers,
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

/// Reads `named`, what each `--pool-issuer` of a line gives, as the issuers whose word is taken for which program calls as a pool's runner (of a pool), with one reader of each, which every request asks by. It asks no issuer anything.
///
/// # Errors
///
/// `usage` where one names no issuer that could be asked, by the flag, and with nothing of what it was given; and `bug` where the machine has no roots of trust to ask an issuer by.
pub(super) fn issuers(named: &[String]) -> Result<ClusterIssuers, Box<Refused>> {
    let read = |name: &String| IssuerName::read(name).map_err(|_| no_issuer(POOL_ISSUER_NAME));
    let named = named.iter().map(read).collect::<Result<Vec<_>, _>>()?;
    ClusterIssuers::new(named).map_err(|why| unbuilt(POOL_ISSUER_NAME, &why))
}

/// Returns what makes the calls of an organisation's pools, as [`calls`] does, on the database that `bind` binds to that organisation, as the endpoints ask it for each request.
pub(super) fn each(
    bind: impl Fn(&OrganisationId) -> Bound + Clone + Send + Sync + 'static,
    keys: Keys,
    issuers: ClusterIssuers,
    stop: watch::Receiver<()>,
) -> impl Fn(&OrganisationId) -> Calls + Clone + Send + Sync + 'static {
    move |organisation| {
        let (keys, issuers, stop) = (keys.clone(), issuers.clone(), stop.clone());
        calls(organisation, bind(organisation), keys, issuers, stop)
    }
}

/// Returns the calls of the pools of `organisation`, which `bound`'s database is bound to, their attempt tokens signed by `keys`, and a pool that is kept with an issuer proven by the word of that one where it is one of `issuers`, in a program whose stop begins as the sender of `stop` is dropped. It asks the database nothing.
pub(super) fn calls(
    organisation: &OrganisationId,
    bound: Bound,
    keys: Keys,
    issuers: ClusterIssuers,
    stop: watch::Receiver<()>,
) -> Calls {
    PoolParts {
        organisation: organisation.clone(),
        access: access_infrastructure::PostgresStore::new(bound.clone()),
        board: board_infrastructure::PostgresStore::new(bound.clone()),
        pools: PostgresPools::new(bound),
        means: Running { stop },
        signatures: keys,
        issuers,
    }
}
