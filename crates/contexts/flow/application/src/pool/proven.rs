// SPDX-License-Identifier: Apache-2.0
//! Whether a call of a pool that is kept with an issuer and a subject is its own runner's (of a pool), by the token that this issuer signed: the pool is read first, in a unit that has ended before anybody is asked, then the pool's own issuer alone is asked, and access judges what it vouches for. Whoever calls is told nothing of why a token proves nothing: the one log line that is written here says it.

use access_application::{
    Away, IssuerName, NotWorkload, Subject, Unvouched, Workload, WorkloadIssuers, is_workload,
};
use flow_domain::{Proof, pool_audience};
use flow_ports::Pools;
use wire::access::OrganisationId;
use wire::object::Id;

use crate::failure::Failure;

/// What a token that an issuer may have signed proves of the call that shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proving {
    /// The call is the runner's (of a pool) of the pool that it names.
    Proven,
    /// It is not known to be: whoever calls is told so in the words of a call that shows no token of ours, whatever the case.
    Refused,
    /// The pool's issuer is away, which says nothing of the call, so that it may be made again.
    Away,
}

/// Returns what `shown`, a text that an issuer may have signed, proves of a call of the pool `id` of `organisation`, which `pools` keeps: that it is the pool's own, where `issuers` hold the pool's issuer and it vouches for the pool's subject, for the pool's audience, at the store's time. A pool that has a pool token is proven by none.
///
/// Each call that is not proven is one log line, the event `flow.pool_proof`, with the organisation, the pool and, as its `code`, the case, and nothing of the token: `refused` at `info`; and `failed` where the issuer is away, at `warn` where it may answer the next time and at `error` where what it answers is no issuer's.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails, or keeps an issuer or a subject that does not read.
pub(super) async fn proven<P: Pools, I: WorkloadIssuers>(
    pools: &P,
    issuers: &I,
    organisation: &OrganisationId,
    id: &Id,
    shown: &str,
) -> Result<Proving, Failure> {
    let (proof, at) = pools.proof(id).await.map_err(Failure::Flow)?;
    let (issuer, subject) = match proof {
        Some(Proof::Issued { issuer, subject }) => (issuer, subject),
        Some(Proof::PoolToken) => return Ok(refused(organisation, id, "pool_token")),
        None => return Ok(refused(organisation, id, "no_pool")),
    };
    let workload = Workload {
        issuer: IssuerName::read(&issuer).map_err(|_| unread(id))?,
        subject: Subject::read(&subject).map_err(|_| unread(id))?,
        audience: pool_audience(organisation, id),
    };
    match is_workload(issuers, shown, &workload, at).await {
        Ok(()) => Ok(Proving::Proven),
        Err(why) => Ok(told(organisation, id, why)),
    }
}

/// Returns the failure of a pool, `id`, whose kept issuer or subject does not read.
fn unread(id: &Id) -> Failure {
    Failure::Flow(flow_ports::Failure::Corrupt(format!(
        "The pool `{id}` keeps an issuer or a subject that does not read."
    )))
}

/// Writes the log line of a call of the pool `id` of `organisation` that is not proven, for the reason `why`, and returns what the call comes to.
fn told(organisation: &OrganisationId, id: &Id, why: NotWorkload) -> Proving {
    let code = why.word();
    match why {
        NotWorkload::Unvouched(Unvouched::Away(Away::Unreachable)) => {
            tracing::warn!(
                event = "flow.pool_proof",
                outcome = "failed",
                org = %organisation,
                pool = %id,
                code
            );
            Proving::Away
        }
        NotWorkload::Unvouched(Unvouched::Away(Away::Unreadable)) => {
            tracing::error!(
                event = "flow.pool_proof",
                outcome = "failed",
                org = %organisation,
                pool = %id,
                code
            );
            Proving::Away
        }
        NotWorkload::Unvouched(
            Unvouched::Unnamed | Unvouched::Elsewhere | Unvouched::Untrusted(_),
        )
        | NotWorkload::Claims(_) => refused(organisation, id, code),
    }
}

/// Writes the log line of a call of the pool `id` of `organisation` that is refused for the case `code`, and returns that it is.
fn refused(organisation: &OrganisationId, id: &Id, code: &str) -> Proving {
    tracing::info!(
        event = "flow.pool_proof",
        outcome = "refused",
        org = %organisation,
        pool = %id,
        code
    );
    Proving::Refused
}
