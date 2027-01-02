// SPDX-License-Identifier: Apache-2.0
//! An organisation's tokens on the board's side: the list of them, judged by the policy in force; and one ended before its time, in the one unit of the board's store in which access's use case ends it, with the line of the log that says so.

use std::slice;

use access_application::{
    Asker, EndAsked, Ended, NotEnded, SignIns, SignedIn, TokenCalls, Tokens, live_tokens,
};
use board_ports::{Busy, Failure, Line, Store};
use wire::Page;
use wire::access::{OrganisationId, TokenId, TokenView};
use wire::endpoints::LONGEST_ANSWER;
use wire::log::Event;

use super::sign_in::board_failed;
use crate::act::permitted::unpermitted;
use crate::caller::caller;
use crate::in_force::{access_failed, read_judging, still_in_force};
use crate::view::page::guidance;

/// The two stores of one organisation, on which access's endpoints list its tokens and end one: what they take as their [`TokenCalls`].
#[derive(Clone, Debug)]
pub struct TokenParts<S, A> {
    /// The organisation, of both.
    pub organisation: OrganisationId,
    /// The board's store.
    pub board: S,
    /// Access's store.
    pub access: A,
}

impl<S, A> TokenCalls for TokenParts<S, A>
where
    S: Store,
    A: SignIns<Unit = S::Unit> + Tokens,
{
    type Access = A;

    fn access(&self) -> &A {
        &self.access
    }

    async fn list(
        &self,
        by: SignedIn,
        after: Option<TokenId>,
        limit: Option<usize>,
    ) -> Result<Page<TokenView>, access_application::Failure> {
        let judging = read_judging(&self.board, &self.access).await;
        let judging = judging.map_err(board_failed)?;
        let asker = Asker {
            organisation: &self.organisation,
            caller: &caller(by, &judging),
            listed: &judging.listed,
            board: None,
        };
        let unit = self.board.begin().await.map_err(board_failed)?;
        let live = live_tokens(&self.access, unit, &asker).await?;
        let start = after.map_or(0, |after| live.partition_point(|token| token.id <= after));
        let none = "No live token that the caller may read stands here.";
        Ok(Page::within(
            live,
            start,
            limit.unwrap_or(Page::<()>::MOST),
            LONGEST_ANSWER,
            |last| last.id.to_string(),
            |total, last| guidance(total, last, after, none),
        ))
    }

    async fn end(
        &self,
        by: SignedIn,
        named: &str,
    ) -> Result<EndAsked, access_application::Failure> {
        let ended = end_token(&self.board, &self.access, &self.organisation, by, named).await;
        Ok(match ended.map_err(board_failed)? {
            Ok(ended) => EndAsked::Ended(ended.view()),
            Err(NotEnded::Refused(refused)) => EndAsked::NotPermitted(unpermitted(&refused)),
            Err(NotEnded::NotKept) => EndAsked::NotKept,
        })
    }
}

/// Ends the token of `organisation`, the organisation of both stores, whose id `named` is, for whoever `by` is under the policy in force, by access's use case of that name on `access`, in one unit of `board`'s, which it begins and finishes; and, where the unit ended it, appends the line that says so, `token.ended`, in that unit, by the caller's actor and through their door, on no card, under the policy that they were judged by. So no token is ended that the log does not say, and the log says none that was not. One that had ended already is answered as it stands, and writes no line.
///
/// # Errors
///
/// [`Failure::Busy`] of [`Busy::Overtaken`] where a policy was kept between the reading of the one in force and the unit: the same end may be asked again, and the policy kept last judges it. And either store's failure, as [`read_judging`] says, and each of its calls. Nothing is then kept, but where the connection was lost as the unit was finished, which leaves it unknown.
pub async fn end_token<S, A>(
    board: &S,
    access: &A,
    organisation: &OrganisationId,
    by: SignedIn,
    named: &str,
) -> Result<Result<Ended, NotEnded>, Failure>
where
    S: Store,
    A: Tokens<Unit = S::Unit>,
{
    let judging = read_judging(board, access).await?;
    let by = caller(by, &judging);
    let unit = board.begin().await?;
    let (unit, in_force) = still_in_force(board, unit, &judging).await?;
    if !in_force {
        return Err(Failure::Busy(Busy::Overtaken));
    }
    let asker = Asker {
        organisation,
        caller: &by,
        listed: &judging.listed,
        board: None,
    };
    let answer = access_application::end_token(access, unit, &asker, named).await;
    let (unit, ended) = match answer.map_err(access_failed)? {
        Ok(ended) => ended,
        Err(refused) => return Ok(Err(refused)),
    };
    if let Ended::Now { token: _, owed } = &ended {
        let (unit, _) = board.now(unit).await?;
        let line = Line {
            card: None,
            event: Event::TokenEnded(owed.clone()),
            actor: *by.actor(),
            via: by.via(),
            policy: judging.policy,
            cause: None,
        };
        let (unit, _) = board.append(unit, slice::from_ref(&line)).await?;
        board.finish(unit).await?;
    }
    Ok(Ok(ended))
}
