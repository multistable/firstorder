// SPDX-License-Identifier: Apache-2.0
//! An installation (of an app), on the board's side: a consent kept with the arrival that tells the engine of it, in one unit; and the line of the log that an installation is owed as it is bound.

use access_application::{Installations, NewConsent};
use board_ports::{Arrival, Failure, Inbox, Line, Store, TraceContext};
use wire::access::{ConsentArrival, InstallationBound};
use wire::board::Via;
use wire::log::Event;

use crate::in_force::access_failed;
use crate::judging::Judging;

/// Keeps `consent` in `unit`, a unit of the organisation's that its caller began and finishes: the consent itself, with its code, by access's store, and then the arrival that tells the engine of it, which names it alone, with `trace` where its caller has one. Both are kept or neither is, since nothing else would find a consent that waits.
///
/// # Errors
///
/// The store's failure, and access's by access's own code: [`Failure::AnotherStore`], of `access_corrupt`, where the consent's member is no member of the organisation, or a consent of its id is kept already; and the rest as each of the two calls says.
pub async fn keep_consent<S, A>(
    board: &S,
    access: &A,
    unit: S::Unit,
    consent: &NewConsent,
    trace: Option<TraceContext>,
) -> Result<S::Unit, Failure>
where
    S: Inbox,
    A: Installations<Unit = S::Unit>,
{
    let kept = access.keep_consent(unit, consent).await;
    let unit = kept.map_err(access_failed)?;
    let told = ConsentArrival {
        consent: consent.id,
    };
    let arrival = Arrival::of_consent(told, trace);
    board.keep_arrivals(unit, &[arrival]).await
}

/// Appends the line that says that an installation is bound, `bound` its payload, to the log of `board` in `unit`, and hands the unit back: in the unit that binds the installation, and after it does. The member did it, from the page that they came back to, though the engine writes it. The line names no card, and the policy of `judging`, by which the member was judged.
///
/// # Errors
///
/// The store's failure, as each of its calls says.
pub async fn append_bound<S: Store>(
    board: &S,
    unit: S::Unit,
    judging: &Judging,
    bound: InstallationBound,
) -> Result<S::Unit, Failure> {
    let (unit, _) = board.now(unit).await?;
    let line = Line {
        card: None,
        actor: bound.member,
        event: Event::InstallationBound(bound),
        via: Via::Page,
        policy: judging.policy,
        cause: None,
    };
    let (unit, _) = board.append(unit, &[line]).await?;
    Ok(unit)
}
