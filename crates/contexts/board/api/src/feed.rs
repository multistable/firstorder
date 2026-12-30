// SPDX-License-Identifier: Apache-2.0
//! The feed over HTTP: where the read of a page is mounted, and what it does once its path is read, before its answer is written.
//!
//! Who reads which line is the board's use case to decide, and nothing is decided here. The page is read whole before its first line is sent, so that a store that fails is answered as a refusal, with its status.

use axum::Router;
use axum::extract::Path;
use axum::extract::rejection::PathRejection;
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use axum::routing::on;
use board_application::{Doing, Sender, Store, access, caller, feed, judging};
use wire::access::OrganisationId;
use wire::endpoints::FEED_AT;

use crate::answer::{Stop, lines, refused};
use crate::read::page;
use crate::{Stores, entered, filter, unread, whole};

/// Returns the feed's endpoint alone, with no answer of its own to any other path. `stores` makes an organisation's stores, as [`endpoints`](crate::endpoints) says.
pub(crate) fn endpoints<S, A, M>(stores: M) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    Router::new().route(
        FEED_AT.path,
        on(
            filter(FEED_AT.method),
            move |path: Result<Path<String>, PathRejection>,
                  method: Method,
                  uri: Uri,
                  headers: HeaderMap| async move {
                match path {
                    Ok(Path(org)) => {
                        whole(
                            "feed".to_owned(),
                            FEED_AT.method,
                            page_of(stores, org, uri, headers),
                        )
                        .await
                    }
                    Err(_) => unread(&method, &uri),
                }
            },
        ),
    )
}

/// Reads the page of the feed of the organisation that `org` names that `uri`'s query asks for.
async fn page_of<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: String,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let work = async {
        let (signed_in, organisation, stores) =
            entered(stores, &org, &headers, Doing::Reading).await?;
        let (after, card) = page(uri.query())?;
        let judging = judging(&stores.board, &stores.access, Doing::Reading).await?;
        let sender = Sender {
            organisation: &organisation,
            caller: &caller(signed_in, &judging),
        };
        Ok::<_, Stop>(
            feed(
                &stores.board,
                &stores.access,
                &judging,
                &sender,
                after,
                card,
            )
            .await?,
        )
    };
    match work.await {
        Ok(page) => lines(&page),
        Err(stop) => refused("feed", FEED_AT.method, stop),
    }
}
