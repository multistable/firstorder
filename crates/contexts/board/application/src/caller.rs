// SPDX-License-Identifier: Apache-2.0
//! Who sends a request: the token that it shows, held to the organisation that its address names; the token's actor, read before the board is touched; and their role under the policy in force.

use access_application::{Bearer, NoBearer, Token, TokenType, no_organisation, role};
use wire::access::Caller;
use wire::{Code, Refusal};

use crate::failed::before_finish;
use crate::in_force::access_failed;
use crate::judging::Judging;

/// Returns the token of ours that a request shows as `shown`, whose organisation is the one that `org`, the text of the request's address, names. It asks no store, so whose stores to ask is known from the token that it returns.
///
/// # Errors
///
/// `not_signed_in` where `shown` is none or no token of ours, whatever `org` is; `no_organisation` where it is a token of ours and `org` is not its organisation's id.
pub fn token_at(org: &str, shown: Option<&str>) -> Result<Token, Box<Refusal>> {
    access_application::token_at(org, shown).map_err(refused)
}

/// Returns the bearer of `token`: its actor and type where the token is live. It reads the token alone, by its hash, outside any unit, and touches nothing of the board.
///
/// # Errors
///
/// `not_signed_in` where the store does not keep the token, or its organisation was removed, whether the token is live or has ended; `token_ended` where any other has ended, by the database's clock; `no_organisation` where it is a token of another organisation than the store's; `busy` or `bug` where access's store failed.
pub async fn bearer<A: access_application::Store>(
    access: &A,
    token: &Token,
) -> Result<Bearer, Box<Refusal>> {
    match access_application::bearer(access, token).await {
        Ok(bearer) => bearer.map_err(refused),
        Err(failure) => Err(Box::new(before_finish(access_failed(failure)))),
    }
}

/// Returns the refusal of a request that has no bearer, for the reason `why`.
fn refused(why: NoBearer) -> Box<Refusal> {
    Box::new(match why {
        NoBearer::Unknown => Refusal::new(
            Code::NotSignedIn,
            "The request shows no token of ours that the program keeps.",
        ),
        NoBearer::Elsewhere => no_organisation(),
        NoBearer::Ended => Refusal::new(Code::TokenEnded, "The request's token has ended."),
    })
}

/// Returns the caller that `bearer` is under `judging`: a laptop's token is the person whose machine it is, with the role that `judging` gives them, and a guest's where it gives them none.
#[must_use]
pub fn caller(bearer: Bearer, judging: &Judging) -> Caller {
    match bearer.r#type {
        TokenType::Laptop => Caller::Laptop {
            actor: bearer.actor,
            role: role(&judging.roles, bearer.actor),
        },
    }
}
