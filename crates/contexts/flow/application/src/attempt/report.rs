// SPDX-License-Identifier: Apache-2.0
//! A report of a turn host, taken: what it says of its attempt kept on the attempt's row, but words that hold a credential, that the attempt was heard to run told to the inbox once, and the answer that says whether the attempt goes on, and while it does, with a token anew before the one that it shows runs out.

use board_application::{Arrival, Inbox, begin, finish, keep_arrivals, leaks, now};
use flow_domain::NotLive;
use flow_ports::TurnHosts;
use wire::access::Signatures;
use wire::flow::{AttemptArrival, AttemptRef, ReportAnswer, ReportCall, StartedArrival};

use super::calls::TurnParts;
use super::check::{Hold, check};
use crate::failure::Failure;
use crate::pool::{AttemptBearer, renewed};

/// Takes `call`, a report of the attempt that `bearer` is of, as [`TurnCalls::report`](super::TurnCalls::report) says. What it says that the turn does is dropped where it holds a credential, as [`leaks`] tells one: the rest is kept, what an earlier report said that the turn does stands, and the answer is the same, since a turn stops for nothing that it was told of its words.
///
/// # Errors
///
/// As it fails.
pub(super) async fn report<A, B, T, S>(
    parts: &TurnParts<A, B, T, S>,
    bearer: &AttemptBearer,
    call: ReportCall,
) -> Result<ReportAnswer, Failure>
where
    B: Inbox,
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
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    // What the turn does is an agent's own words, which no command brought, so that the board's own refusal never read them.
    let doing = call.doing.filter(|doing| !leaks(doing.as_str()));
    let report = ReportCall {
        doing,
        spend: kept.grown(&call.spend),
    };
    let kept_on = hosts.keep_report(unit, attempt, &report, at).await;
    let unit = kept_on.map_err(Failure::Flow)?;
    let first = kept.spent.is_none().then(|| started(attempt));
    let unit = keep_arrivals(board, unit, first.as_slice()).await;
    let unit = unit.map_err(Failure::Board)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    let stop = live.is_err();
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
