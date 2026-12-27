// SPDX-License-Identifier: Apache-2.0
//! The organisation that `serve` makes as it starts, by access's act, with the policy's first owner named first in it; one that is kept already is left as it is.

use access_application::{Founders, Made, NewOrganisation, Store, make_organisation, owners};
use cli::Refused;
use pg::{Address, Database};
use wire::policy::People;

use crate::machine::drawn;
use crate::refusals::unkept;

/// Makes the organisation that `serve` makes as it starts, by access's act, whose store `access` is, in a unit that it begins on `database`, which is bound to no organisation: its row, the platform's actor and the first owner that `people` lists, named first in it, each actor kept with an id drawn at random where access keeps none. One that is kept already is left as it is, which is no refusal, so that every start after the first makes nothing. It writes access's rows alone: no line of the log says that `serve` made it, and the first owner has no grant, since the policy says what each person may do there. Where the policy names no owner, it makes none, since an organisation is made with the person named first in it. The database is named by `address` in what it says.
///
/// # Errors
///
/// `usage` where the organisation was removed, whose id is never given again; `busy` where a lock or a connection was not given in time; `away` where the database is not reached, or went as the unit was being kept, which leaves it unknown whether it was kept, and a new start finds it kept or makes it; `bug` where randomness is not given, or the store fails otherwise.
pub(super) async fn made(
    access: &access_infrastructure::PostgresStore,
    database: &Database,
    people: &People,
    address: &Address,
) -> Result<(), Box<Refused>> {
    let Some(first) = owners(people).into_iter().next() else {
        return Ok(());
    };
    let new = NewOrganisation { first };
    let ids = Founders {
        platform: drawn()?,
        first: drawn()?,
    };
    let made = async {
        let unit = access_infrastructure::begin(database).await?;
        match make_organisation(access, unit, &new, ids).await? {
            Made::New((unit, founders)) => {
                access.finish(unit).await?;
                Ok(Made::New(founders))
            }
            Made::Kept => Ok(Made::Kept),
            Made::Removed => Ok(Made::Removed),
        }
    }
    .await
    .map_err(|failure| {
        unkept(
            failure,
            address,
            "The organisation's making",
            super::COMMAND,
        )
    })?;
    match made {
        Made::New(Founders {
            platform: _,
            first: _,
        })
        | Made::Kept => Ok(()),
        Made::Removed => Err(Refused::usage(
            &format!(
                "The organisation `{}` that `serve` makes as it starts was removed from the database at `{address}`, and its id is never given again.",
                crate::database::local_id()?
            ),
            "Serve a database in which that organisation was never removed.",
        )),
    }
}
