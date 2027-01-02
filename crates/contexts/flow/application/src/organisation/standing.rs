// SPDX-License-Identifier: Apache-2.0
//! How an organisation stands, told to whoever may read its boards: the pause that stands, with what it has yet to stop, whether its policy names a repository, and whether a turn was ever begun. It is read in one unit, with no lock, and nothing of it is kept.

use std::collections::BTreeMap;
use std::future::Future;

use access_application::{
    Asker, NoSignIn, Resource, SignInSecret, SignIns, Target, Token, permitted,
};
use board_application::{
    Doing, SignedIn, Store, bearer, begin, caller, judging, person_at_a_page, turn_begun,
    unpermitted,
};
use flow_domain::Pause;
use flow_ports::Readers;
use hidden_text::hides;
use wire::Refusal;
use wire::access::Permission;
use wire::board::ActorId;
use wire::flow::{OrganisationState, StandingPause};

use crate::advance::CardParts;
use crate::failure::Failure;

/// What a member of one organisation asks the flow of the whole of it, as one value that holds what it runs on: an endpoint calls it, and knows no store.
pub trait OrganisationCalls: Send + Sync {
    /// Returns whose live token `token` is, before the policy in force is read. It opens no unit and writes nothing.
    ///
    /// # Errors
    ///
    /// The refusal of a token that signs nobody in, and `busy` or `bug` where access's store fails, as the board's [`bearer`] says.
    fn member_of(
        &self,
        token: &Token,
    ) -> impl Future<Output = Result<SignedIn, Box<Refusal>>> + Send;

    /// Returns the person whom the browser that shows `secret` is signed in as, at a page, before the policy in force is read, or why it is signed in as nobody. To find the sign-in is to use it, as the board's [`person_at_a_page`] says, which is all that it writes.
    ///
    /// # Errors
    ///
    /// `busy` and `bug` where access's store fails.
    fn member_at_a_page(
        &self,
        secret: &SignInSecret,
    ) -> impl Future<Output = Result<Result<SignedIn, NoSignIn>, Box<Refusal>>> + Send;

    /// Returns how the organisation stands, to `reader`, where access's check gives them `board.read` at the organisation: no second rule says who is a member. The pause names whoever paused it as the policy in force does, and nobody where that lists nobody of their actor. Nothing of the flow's or of the log is read before the check, and nothing is locked or written.
    ///
    /// # Errors
    ///
    /// The failure of a store once the policy in force was read. Any other refusal is the answer's own: `not_permitted`, as the board's [`unpermitted`] says it, and `busy` and `bug` where the policy in force was not read.
    fn state(
        &self,
        reader: SignedIn,
    ) -> impl Future<Output = Result<Result<OrganisationState, Box<Refusal>>, Failure>> + Send;
}

impl<A, B, R> OrganisationCalls for CardParts<A, B, R>
where
    A: SignIns<Unit = B::Unit>,
    B: Store,
    R: Readers<Unit = B::Unit>,
{
    async fn member_of(&self, token: &Token) -> Result<SignedIn, Box<Refusal>> {
        bearer(&self.access, token, Doing::Reading).await
    }

    async fn member_at_a_page(
        &self,
        secret: &SignInSecret,
    ) -> Result<Result<SignedIn, NoSignIn>, Box<Refusal>> {
        person_at_a_page(&self.access, secret, Doing::Reading).await
    }

    async fn state(
        &self,
        reader: SignedIn,
    ) -> Result<Result<OrganisationState, Box<Refusal>>, Failure> {
        let (access, board) = (&self.access, &self.board);
        let judging = match judging(board, access, Doing::Reading).await {
            Ok(judging) => judging,
            Err(refusal) => return Ok(Err(refusal)),
        };
        let caller = caller(reader, &judging);
        let asker = Asker {
            organisation: &self.organisation,
            caller: &caller,
            listed: &judging.listed,
            board: None,
        };
        let whole = Resource {
            organisation: self.organisation.clone(),
            target: Target::Organisation,
        };
        let unit = begin(board).await.map_err(Failure::Board)?;
        let checked = permitted(access, unit, &asker, &[Permission::BoardRead], &whole).await;
        let (unit, allowed) = checked.map_err(Failure::Access)?;
        if let Err(refused) = allowed {
            return Ok(Err(unpermitted(&refused)));
        }
        let (unit, paused) = self.readers.standing(unit).await.map_err(Failure::Flow)?;
        let (unit, had_turn) = turn_begun(board, unit).await.map_err(Failure::Board)?;
        drop(unit);
        Ok(Ok(OrganisationState {
            paused: paused.map(|(pause, stopping)| told(pause, stopping, &judging.names)),
            has_repository: judging.has_repository,
            had_turn,
        }))
    }
}

/// Returns `pause`, which has `stopping` attempts yet to stop, as a member is told it: by whom by the name that `names` gives their actor, and its reason as it was written, with whether it holds hidden text. A count past the greatest that is told is told as that.
fn told(pause: Pause, stopping: u64, names: &BTreeMap<ActorId, String>) -> StandingPause {
    // Its line is not told: every member reads it in the feed.
    let Pause {
        since,
        by,
        why,
        line: _,
    } = pause;
    StandingPause {
        since,
        by,
        name: names.get(&by).cloned(),
        reason_hides: why.as_deref().is_some_and(hides),
        reason: why,
        stopping: u32::try_from(stopping).unwrap_or(u32::MAX),
    }
}

#[cfg(test)]
mod tests;
