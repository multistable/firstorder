// SPDX-License-Identifier: Apache-2.0
//! The making of an automation, which no caller asks for, and which no check judges: whoever runs the program makes it on the database, with the one token that it acts by.

use access_domain::{Bearer, Token, TokenType};
use access_ports::{Automation, Automations, Failure};
use wire::access::OrganisationId;
use wire::board::ActorId;
use wire::object::Id;

/// Why [`make_automation`] did not make an automation: nothing was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmakeable {
    /// The organisation is not there, or was removed: which of the two is not said.
    NoOrganisation,
    /// The organisation has an automation of the id already.
    Taken,
}

/// Makes the automation `id` of `organisation`, the organisation of `store`, in `unit`, a unit of the board's store that its caller began, and which its caller finishes: under the tokens' lock it keeps the automation, whose actor is `actor`, an id that its caller drew, and then a token for it, which lasts from the unit's time; and returns the token, written from `random`, 32 bytes that its caller drew at random, this once, since the store keeps its hash alone. Of an organisation that is not there and an id that is taken, the first is told.
///
/// It is asked by no caller of the organisation's, and so nobody is judged here: whoever holds the address of the migrations' database role asks, who may write the same rows already. Only the program's own command calls it.
///
/// # Errors
///
/// [`Failure::Misused`] where `store` is another organisation's than `organisation`, which keeps nothing: a token is looked up in the organisation that its text names alone; and the store's failure, as each of its calls says. The unit is then dropped, as where the automation is not made, and keeps nothing.
pub async fn make_automation<S: Automations>(
    store: &S,
    unit: S::Unit,
    organisation: &OrganisationId,
    id: &Id,
    actor: ActorId,
    random: &[u8; 32],
) -> Result<Result<(S::Unit, Token), Unmakeable>, Failure> {
    if !store.is_of(organisation) {
        return Err(Failure::Misused(
            "An automation was asked for in another organisation than the store's: its token is kept in the organisation that its text names.",
        ));
    }
    let unit = store.lock_tokens(unit).await?;
    let (unit, kept) = store.automation(unit, id, actor).await?;
    match kept {
        Automation::New => {}
        Automation::Kept => return Ok(Err(Unmakeable::Taken)),
        Automation::NoOrganisation => return Ok(Err(Unmakeable::NoOrganisation)),
    }
    let token = Token::made(TokenType::Automation, organisation, random);
    let unit = store
        .keep_token(unit, &token.hash(), &Bearer::Automation(actor))
        .await?;
    Ok(Ok((unit, token)))
}
