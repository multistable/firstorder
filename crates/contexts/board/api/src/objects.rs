// SPDX-License-Identifier: Apache-2.0
//! The configured objects over HTTP: where the read of each is mounted, and what it does once its path is read, before its answer is written.
//!
//! A read of an object holds the token to the organisation that its path names, as every endpoint does, and then asks the board's use case, which asks access's check for the permission that the endpoint's row of the table declares: nothing of who may read is decided here.

use axum::Router;
use axum::extract::Path;
use axum::extract::rejection::PathRejection;
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use axum::routing::on;
use board_application::{Doing, Sender, Store, access, caller, judging, settings};
use wire::access::OrganisationId;
use wire::endpoints::SETTINGS_AT;

use crate::answer::{Stop, answered, refused};
use crate::{Stores, entered, filter, unread, whole};

/// Returns the objects' endpoints alone, with no answer of their own to any other path. `stores` makes an organisation's stores, as [`endpoints`](crate::endpoints) says.
pub(crate) fn endpoints<S, A, M>(stores: M) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    Router::new().route(
        SETTINGS_AT.path,
        on(
            filter(SETTINGS_AT.method),
            move |path: Result<Path<String>, PathRejection>,
                  method: Method,
                  uri: Uri,
                  headers: HeaderMap| async move {
                match path {
                    Ok(Path(org)) => {
                        whole(
                            "settings".to_owned(),
                            SETTINGS_AT.method,
                            settings_of(stores, org, headers),
                        )
                        .await
                    }
                    Err(_) => unread(&method, &uri),
                }
            },
        ),
    )
}

/// Reads the settings of the organisation that `org` names.
async fn settings_of<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: String,
    headers: HeaderMap,
) -> Response {
    let work = async {
        let (actor, organisation, stores) = entered(stores, &org, &headers, Doing::Reading).await?;
        let judging = judging(&stores.board, &stores.access, Doing::Reading).await?;
        let sender = Sender {
            organisation: &organisation,
            caller: &caller(actor, &judging),
        };
        Ok::<_, Stop>(settings(&stores.board, &stores.access, &judging, &sender).await?)
    };
    match work.await {
        Ok(object) => answered("settings", object),
        Err(stop) => refused("settings", SETTINGS_AT.method, stop),
    }
}
