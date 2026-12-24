// SPDX-License-Identifier: Apache-2.0
//! Who sends a request: the actor of the token that it shows, read before the board is touched, and their role under the policy in force.

use access_application::{Bearer, NoBearer, TokenType, role};
use wire::access::Caller;
use wire::{Code, Refusal};

use crate::failed::before_finish;
use crate::in_force::access_failed;
use crate::judging::Judging;

/// Returns the bearer of `shown`, the text of a token: its actor and type where the token is live. It reads the token alone, by its hash, outside any unit, and touches nothing of the board.
///
/// # Errors
///
/// `not_signed_in` where `shown` is none, no token of ours, or one that the store does not keep; `token_ended` where it has ended, by the database's clock; `busy` or `bug` where access's store failed.
pub async fn bearer<A: access_application::Store>(
    access: &A,
    shown: Option<&str>,
) -> Result<Bearer, Box<Refusal>> {
    match access_application::bearer(access, shown).await {
        Ok(Ok(bearer)) => Ok(bearer),
        Ok(Err(NoBearer::Unknown)) => Err(Box::new(Refusal::new(
            Code::NotSignedIn,
            "The request shows no token of ours that the program keeps.",
        ))),
        Ok(Err(NoBearer::Ended)) => Err(Box::new(Refusal::new(
            Code::TokenEnded,
            "The request's token has ended.",
        ))),
        Err(failure) => Err(Box::new(before_finish(access_failed(failure)))),
    }
}

/// Returns the caller that `bearer` is under `judging`: a laptop's token is the person whose machine it is, with the role that the policy in force gives their address, and a guest's where it lists them not.
#[must_use]
pub fn caller(bearer: Bearer, judging: &Judging) -> Caller {
    match bearer.r#type {
        TokenType::Laptop => Caller::Laptop {
            actor: bearer.actor,
            role: role(&judging.roles, bearer.actor),
        },
    }
}
