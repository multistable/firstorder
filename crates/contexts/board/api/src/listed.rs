// SPDX-License-Identifier: Apache-2.0
//! The lists that a caller reads of an organisation over HTTP, its open cards and the asks that wait on them: where each is mounted, and what a read of it does once its path is read.
//!
//! Each holds the token to the organisation that its path names, as every endpoint does, reads its query, and then asks the board's use case, which asks access's check which cards the caller reads: nothing of who is listed what is decided here.

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use board_application::{Store, access, list_asks, list_cards};
use firstorder_http::{Asked, answered};
use wire::access::OrganisationId;
use wire::endpoints::{ASKS_AT, CARDS_AT};

use crate::Stores;
use crate::answer::Stop;
use crate::mounted::{entered, mounted};
use crate::read::{asks, cards};

/// Returns the endpoints of the two lists alone, with no answer of their own to any other path or method, a card's create at the path of the cards among them. `stores` makes an organisation's stores, as [`endpoints`](crate::endpoints) says.
pub(crate) fn endpoints<S, A, M>(stores: M) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    let waiting = stores.clone();
    mounted(
        CARDS_AT,
        |_| "cards",
        move |asked, org, request| page(stores, asked, org, request),
    )
    .merge(mounted(
        ASKS_AT,
        |_| "asks",
        move |asked, org, request| page_of_asks(waiting, asked, org, request),
    ))
}

/// Reads the page of the open cards that the query of `request` names, of the organisation that `org` names, with the counts beside it, and returns the answer to what was `asked`.
async fn page<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    asked: Asked,
    org: String,
    request: Request,
) -> Result<Response, Stop> {
    let (head, _) = request.into_parts();
    let entered = entered(stores, &asked, &org, &head.headers).await?;
    let of = cards(head.uri.query())?;
    let by = entered.judged().await?;
    let page = list_cards(&by.board, &by.access, &by.judging, &by.sender(), &of).await?;
    Ok(answered(&asked, page)?)
}

/// Reads the page of the asks that wait for the caller, or on the card that the query of `request` names, of the organisation that `org` names, with what is so of the whole list beside it, and returns the answer to what was `asked`.
async fn page_of_asks<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    asked: Asked,
    org: String,
    request: Request,
) -> Result<Response, Stop> {
    let (head, _) = request.into_parts();
    let entered = entered(stores, &asked, &org, &head.headers).await?;
    let of = asks(head.uri.query())?;
    let by = entered.judged().await?;
    let page = list_asks(&by.board, &by.access, &by.judging, &by.sender(), &of).await?;
    Ok(answered(&asked, page)?)
}
