// SPDX-License-Identifier: Apache-2.0
//! The lease that a beat holds while it works: when it is due a renewal, by the runtime's clock, and why the beat could not renew it.

use std::time::Duration;

use flow_application::{Engine, Failure, Lease, LeaseNumber, RENEW_SECONDS};
use tokio::time::Instant;

/// Why a beat could not renew its lease, or found it another's as it looked in an organisation, which ends the beat: the lease may be another engine's by then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unrenewed {
    /// The lease no longer stood: it had run out, or another engine had claimed a later one.
    Gone,
    /// The renewal failed, as given. The lease stands until its end, and the next beat asks for it again.
    Failed(Failure),
}

/// The lease that a beat holds, with when it was last asked for.
pub(crate) struct Holding {
    /// The lease, as the hold or the last renewal answered it.
    pub(crate) lease: Lease,
    /// Why the beat could not renew it, once it could not, or that a look found it another's.
    pub(crate) unrenewed: Option<Unrenewed>,
    /// When the beat last asked for it, read before the asking, so that the lease stands for its whole length after this at least.
    asked: Instant,
}

impl Holding {
    /// Holds the lease of the engine whose lease is numbered `mine`, or that has none, as [`Engine::hold`] does. None where another engine's lease stands.
    ///
    /// # Errors
    ///
    /// As [`Engine::hold`] fails.
    pub(crate) async fn of<E: Engine>(
        engine: &E,
        mine: Option<LeaseNumber>,
    ) -> Result<Option<Self>, Failure> {
        let asked = Instant::now();
        let held = engine.hold(mine).await?;
        Ok(held.map(|lease| Self {
            lease,
            unrenewed: None,
            asked,
        }))
    }

    /// Returns whether the beat may take up more work for its lease: it renews the lease first where [`RENEW_SECONDS`] have gone since it was last asked for, and may take up nothing more, now or later, once it could not.
    pub(crate) async fn stands<E: Engine>(&mut self, engine: &E) -> bool {
        if self.unrenewed.is_some() {
            return false;
        }
        let asked = Instant::now();
        if asked.duration_since(self.asked) < Duration::from_secs(RENEW_SECONDS.into()) {
            return true;
        }
        match engine.renew(self.lease.number).await {
            Ok(Some(lease)) => {
                self.lease = lease;
                self.asked = asked;
            }
            Ok(None) => self.unrenewed = Some(Unrenewed::Gone),
            Err(failure) => self.unrenewed = Some(Unrenewed::Failed(failure)),
        }
        self.unrenewed.is_none()
    }
}
