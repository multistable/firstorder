// SPDX-License-Identifier: Apache-2.0
//! The making of an organisation: its row, the platform's actor and its first member, in one unit.

use access_ports::{Failure, NewOrganisation, Organisation, Store};
use wire::board::ActorId;

/// What [`make_organisation`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Made {
    /// The organisation was made, and kept, with these actors.
    New {
        /// The platform's actor.
        platform: ActorId,
        /// The actor of the person named first in it, its first member.
        first: ActorId,
    },
    /// An organisation of the id was kept already, and was not removed: nothing was written.
    Kept,
    /// An organisation of the id was removed: its id is never given again, and nothing was written.
    Removed,
}

/// Makes the organisation `new` of `store`, the organisation that the store was built for, in `unit`, which its caller began bound to no organisation, and which `store` finishes: its row, and then, bound to its id, the platform's actor, kept with `platform` where the store keeps none, the actor of the person named first in it, kept with `first` where the store keeps none of their address, and that person's membership. All of it is kept, or none. Where an organisation of the id is kept already, removed or not, it writes nothing.
///
/// # Errors
///
/// The store's failure, as each of its calls says; the unit is then dropped, and keeps nothing, but where the connection went as it was being kept, which leaves it unknown whether it was.
pub async fn make_organisation<S: Store>(
    store: &S,
    unit: S::Unit,
    new: &NewOrganisation,
    platform: ActorId,
    first: ActorId,
) -> Result<Made, Failure> {
    let (unit, kept) = store.organisation(unit).await?;
    match kept {
        Organisation::New => {}
        Organisation::Kept => return Ok(Made::Kept),
        Organisation::Removed => return Ok(Made::Removed),
    }
    let (unit, platform) = store.platform(unit, platform).await?;
    let (unit, first) = store.actor(unit, &new.first, first).await?;
    let unit = store.member(unit, first).await?;
    store.finish(unit).await?;
    Ok(Made::New { platform, first })
}
