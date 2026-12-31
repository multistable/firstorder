// SPDX-License-Identifier: Apache-2.0
//! The feed over HTTP: where the read of a page is mounted, and what it does once its path is read.
//!
//! Who reads which line is the board's use case to decide, and nothing is decided here. The page is read whole before its first line is sent, so that a store that fails is answered as a refusal, with its status.

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use board_application::{Store, access, feed};
use firstorder_http::{Asked, lines};
use wire::access::OrganisationId;
use wire::endpoints::FEED_AT;

use crate::Stores;
use crate::answer::Stop;
use crate::mounted::{entered, mounted};
use crate::read::page;

/// Returns the feed's endpoint alone, with no answer of its own to any other path. `stores` makes an organisation's stores, as [`endpoints`](crate::endpoints) says.
pub(crate) fn endpoints<S, A, M>(stores: M) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    mounted(
        FEED_AT,
        |_| "feed",
        move |asked, org, request| page_of(stores, asked, org, request),
    )
}

/// Reads the page of the feed of the organisation that `org` names that the query of `request` asks for, and returns the answer to what was `asked`, which is the page's lines and no envelope.
async fn page_of<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    asked: Asked,
    org: String,
    request: Request,
) -> Result<Response, Stop> {
    let (head, _) = request.into_parts();
    let entered = entered(stores, &asked, &org, &head.headers).await?;
    let (after, card) = page(head.uri.query())?;
    let by = entered.judged().await?;
    let (board, access) = (&by.board, &by.access);
    let page = feed(board, access, &by.judging, &by.sender(), after, card).await?;
    Ok(lines(&page)?)
}
