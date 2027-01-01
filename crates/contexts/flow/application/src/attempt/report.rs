// SPDX-License-Identifier: Apache-2.0
//! A report of a turn host, taken: what it says of its attempt kept on the attempt's row, but words that hold a credential, that the attempt was heard to run told to the inbox once, and the answer that says whether the attempt goes on, and while it does, with a token anew before the one that it shows runs out. No attempt goes on while its organisation is paused: the report's own unit reads the pause and marks the attempt as stopped, so that it is told to stop whether an engine runs or not.

use board_application::{Arrival, Inbox, begin, finish, keep_arrivals, leaks, now};
use flow_domain::NotLive;
use flow_ports::{Pools, TurnHosts};
use wire::access::Signatures;
use wire::flow::{AttemptArrival, AttemptRef, ReportAnswer, ReportCall, StartedArrival};

use super::calls::TurnParts;
use super::check::{Hold, check};
use crate::failure::Failure;
use crate::pool::{AttemptBearer, renewed};

/// Takes `call`, a report of the attempt that `bearer` is of, as [`TurnCalls::report`](super::TurnCalls::report) says. What it says that the turn does is dropped where it holds a credential, as [`leaks`] tells one: the rest is kept, what an earlier report said that the turn does stands, and the answer is the same, so that no turn stops for its agent's words.
///
/// # Errors
///
/// As it fails.
pub(super) async fn report<A, B, P, T, S>(
    parts: &TurnParts<A, B, P, T, S>,
    bearer: &AttemptBearer,
    call: ReportCall,
) -> Result<ReportAnswer, Failure>
where
    B: Inbox,
    P: Pools<Unit = B::Unit>,
    T: TurnHosts<Unit = B::Unit>,
    S: Signatures,
{
    let (board, hosts, attempt) = (&parts.board, &parts.hosts, bearer.attempt);
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, kept, live) = check(hosts, unit, bearer, Hold::Alone).await?;
    let Some(kept) = kept.filter(|_| live != Err(NotLive::Gone)) else {
        // There is no row to keep the report on, and the unit is dropped with nothing written.
        return Ok(ReportAnswer {
            stop: true,
            attempt_token: None,
        });
    };
    // Shared until the unit ends, so that the answer is never given by a pause that is older than
    // one that was kept: a pause that is being kept is waited for, and read as it was left, and
    // one that comes later waits for this report, whose attempt is stopped by the next.
    let shared = parts.pools.share_organisation(unit).await;
    let (unit, pause) = shared.map_err(Failure::Flow)?;
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    // What the turn does is an agent's own words, which no command brought, so that the board's own refusal never read them.
    let doing = call.doing.filter(|doing| !leaks(doing.as_str()));
    let report = ReportCall {
        doing,
        spend: kept.grown(&call.spend),
    };
    let kept_on = hosts.keep_report(unit, attempt, &report, at).await;
    let mut unit = kept_on.map_err(Failure::Flow)?;
    if pause.is_some() && live.is_ok() {
        let marked = hosts.mark_stopped(unit, attempt, at).await;
        unit = marked.map_err(Failure::Flow)?;
    }
    let first = kept.spent.is_none().then(|| started(attempt));
    let unit = keep_arrivals(board, unit, first.as_slice()).await;
    let unit = unit.map_err(Failure::Board)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    let stop = pause.is_some() || live.is_err();
    // Signed once the unit is kept, so that nothing outside the store is asked while a unit is open.
    let attempt_token = if stop {
        None
    } else {
        renewed(&parts.organisation, bearer, at, &parts.signatures).await?
    };
    Ok(ReportAnswer {
        stop,
        attempt_token,
    })
}

/// Returns the arrival that says that `attempt` was heard to run.
fn started(attempt: AttemptRef) -> Arrival {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = attempt;
    let told = AttemptArrival::Started(StartedArrival {
        card,
        turn,
        attempt,
    });
    Arrival::of_attempt(told, None)
}
