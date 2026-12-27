// SPDX-License-Identifier: Apache-2.0
//! An organisation made whole, in one unit: what access and the board keep of it, and the engine's place in its log.

use board_application::{MadeWhole, Making, Store, finish};
use wire::access::OrgCreated;

use crate::Failure;

/// Makes the organisation of `making` whole, in `unit`, which its caller began bound to no organisation, and which this finishes: by the board's use case on `board` and `access`, its row, the platform's actor, its first admin, its policy and the first lines of its log; and on `flow`, the engine's place in its log, before the first line. All of it is kept, or none. Where an organisation of the id is kept already, removed or not, or the id holds a policy with none, it writes nothing.
///
/// It writes across organisations' own rows, so it runs as the migrations' database role, which no row rule binds.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store or access's fails, as the board's use case says, and [`Failure::Flow`] where the flow's does; nothing is kept then, but where the connection went as the unit was being kept, which leaves it unknown whether it was, and the same making again finds it kept or makes it.
pub async fn make_organisation<B, A, F>(
    board: &B,
    access: &A,
    flow: &F,
    unit: B::Unit,
    making: &Making,
) -> Result<MadeWhole<OrgCreated>, Failure>
where
    B: Store,
    A: board_application::access::Store<Unit = B::Unit>,
    F: flow_ports::Store<Unit = B::Unit>,
{
    let made = board_application::make_organisation(board, access, unit, making)
        .await
        .map_err(Failure::Board)?;
    let (unit, created) = match made {
        MadeWhole::New(made) => made,
        MadeWhole::Kept => return Ok(MadeWhole::Kept),
        MadeWhole::Removed => return Ok(MadeWhole::Removed),
        MadeWhole::PolicyKept => return Ok(MadeWhole::PolicyKept),
    };
    let unit = flow.make_place(unit).await.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(MadeWhole::New(created))
}
