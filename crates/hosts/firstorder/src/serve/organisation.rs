// SPDX-License-Identifier: Apache-2.0
//! The one organisation that `serve` serves, made as it starts by access's act, with the policy's first owner named first in it; one that is kept already is left as it is.

use access_application::{Made, NewOrganisation, make_organisation, owners};
use cli::Refused;
use pg::{Address, Database};
use wire::policy::People;

use super::first_token::drawn;
use crate::refusals::unkept;

/// Makes the one organisation that the program serves, by access's act, whose store `access` is, in a unit that it begins on `database`, which is bound to no organisation: its row, the platform's actor and the first owner that `people` lists, named first in it, each actor kept with an id drawn at random where access keeps none. One that is kept already is left as it is, which is no refusal, so that every start after the first makes nothing. Where the policy names no owner, it makes none, since an organisation is made with the person named first in it. The database is named by `address` in what it says.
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
    let new = NewOrganisation {
        id: crate::database::local_id()?,
        first,
    };
    let (platform, first) = (drawn()?, drawn()?);
    let made = async {
        let unit = access_infrastructure::begin(database).await?;
        make_organisation(access, unit, &new, platform, first).await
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
        Made::New {
            platform: _,
            first: _,
        }
        | Made::Kept => Ok(()),
        Made::Removed => Err(Refused::usage(
            &format!(
                "The organisation `{}` that the program serves was removed from the database at `{address}`, and its id is never given again.",
                new.id
            ),
            "Serve a database in which that organisation was never removed.",
        )),
    }
}
