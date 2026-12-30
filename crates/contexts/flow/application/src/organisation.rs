// SPDX-License-Identifier: Apache-2.0
//! An organisation made whole, in one unit: what access and the board keep of it, and the engine's place in its log.

use board_application::{MadeWhole, Making, Store, finish};
use wire::access::OrgCreated;

use crate::Failure;

/// Why [`make_organisation`] did not make an organisation, or does not know whether it made one, from a closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unmade {
    /// A store failed before the unit was kept, or refused to keep it, so nothing was kept.
    Failed(Failure),
    /// The connection went as the unit was being kept, before the database answered, so all of the organisation may be kept, or none of it.
    Unknown,
}

/// Makes the organisation of `making` whole, in `unit`, which its caller began bound to no organisation, and which this finishes: by the board's use case on `board` and `access`, its row, the platform's actor, its first admin, with their first token where `making` gives one, its policy, with the files that `making` gives, and the first lines of its log; and on `flow`, the engine's place in its log, before the first line. All of it is kept, or none. Where an organisation of the id is kept already, removed or not, or the id holds a policy with none, it writes nothing.
///
/// It writes across organisations' own rows, so it runs as the migrations' database role, which no row rule binds.
///
/// # Errors
///
/// [`Unmade::Failed`] where nothing was kept: with [`Failure::Board`] where the board's store or access's fails, as the board's use case says, and [`Failure::Flow`] where the flow's does; and [`Unmade::Unknown`] where the connection went as the unit was being kept. The same making again finds the organisation kept, or makes it.
pub async fn make_organisation<B, A, F>(
    board: &B,
    access: &A,
    flow: &F,
    unit: B::Unit,
    making: &Making,
) -> Result<MadeWhole<OrgCreated>, Unmade>
where
    B: Store,
    A: board_application::access::Store<Unit = B::Unit>,
    F: flow_ports::Store<Unit = B::Unit>,
{
    let made = board_application::make_organisation(board, access, unit, making)
        .await
        .map_err(|failure| Unmade::Failed(Failure::Board(failure)))?;
    let (unit, created) = match made {
        MadeWhole::New(made) => made,
        MadeWhole::Kept => return Ok(MadeWhole::Kept),
        MadeWhole::Removed => return Ok(MadeWhole::Removed),
        MadeWhole::PolicyKept => return Ok(MadeWhole::PolicyKept),
    };
    let unit = flow
        .make_place(unit)
        .await
        .map_err(|failure| Unmade::Failed(Failure::Flow(failure)))?;
    match finish(board, unit).await {
        Ok(()) => Ok(MadeWhole::New(created)),
        Err(board_application::Failure::Lost) => Err(Unmade::Unknown),
        Err(
            failure @ (board_application::Failure::Busy(_)
            | board_application::Failure::Raced
            | board_application::Failure::Misused(_)
            | board_application::Failure::Unread(_)
            | board_application::Failure::Corrupt(_)),
        ) => Err(Unmade::Failed(Failure::Board(failure))),
    }
}
