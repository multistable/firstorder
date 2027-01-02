// SPDX-License-Identifier: Apache-2.0
//! An organisation made whole, in one unit: what access and the board keep of it, and the engine's place in its log. And how such a unit ends, for this making and for a pool's: what it makes is kept, or is known not to be, or may be either. How an organisation stands, as a member is told it, is in `standing`.

mod standing;

use board_application::{MadeWhole, Making, Store, finish};
use wire::access::OrgCreated;

use crate::Failure;

pub use standing::OrganisationCalls;

/// Why an organisation, or a pool with its token, was not made, or is not known to be, from a closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unmade {
    /// A store failed before the unit was kept, or refused to keep it, or the program could not begin, so nothing was kept.
    Failed(Failure),
    /// The connection went as the unit was being kept, before the database answered, so all of what was to be made may be kept, or none of it.
    Unknown,
}

impl From<Failure> for Unmade {
    /// Returns a making that failed as `failure` before its unit was sent to be kept.
    fn from(failure: Failure) -> Self {
        Self::Failed(failure)
    }
}

/// Finishes `unit`, which holds all of what was to be made, on `board`.
///
/// # Errors
///
/// [`Unmade::Unknown`] where the connection went as the unit was being kept, and [`Unmade::Failed`] for every other failure, after which nothing is kept.
pub(crate) async fn keep<B: Store>(board: &B, unit: B::Unit) -> Result<(), Unmade> {
    finish(board, unit).await.map_err(|failure| match failure {
        board_application::Failure::Lost => Unmade::Unknown,
        board_application::Failure::Busy(_)
        | board_application::Failure::Raced
        | board_application::Failure::Misused(_)
        | board_application::Failure::Unread(_)
        | board_application::Failure::Corrupt(_)
        | board_application::Failure::AnotherStore {
            code: _,
            sentence: _,
        } => Unmade::Failed(Failure::Board(failure)),
    })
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
        .map_err(Failure::Board)?;
    let (unit, created) = match made {
        MadeWhole::New(made) => made,
        MadeWhole::Kept => return Ok(MadeWhole::Kept),
        MadeWhole::Removed => return Ok(MadeWhole::Removed),
        MadeWhole::PolicyKept => return Ok(MadeWhole::PolicyKept),
    };
    let unit = flow.make_place(unit).await.map_err(Failure::Flow)?;
    keep(board, unit).await?;
    Ok(MadeWhole::New(created))
}
