// SPDX-License-Identifier: Apache-2.0
//! The configured objects over HTTP: where the read of each is mounted, and what it does once its path is read, before its answer is written.
//!
//! A read of an object holds the token to the organisation that its path names, as every endpoint does, and then asks the board's use case. The permission that its row of the table declares is not asked of its caller yet.

use axum::Router;
use axum::extract::Path;
use axum::extract::rejection::PathRejection;
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use axum::routing::on;
use board_application::{Store, access, settings};
use wire::Refusal;
use wire::access::OrganisationId;
use wire::endpoints::SETTINGS_AT;

use crate::answer::{Endpoint, Stop, answered, refused};
use crate::{Stores, entered, filter, unread, whole};

/// Returns the objects' endpoints alone, with no answer of their own to any other path. `stores` makes an organisation's stores, as [`endpoints`](crate::endpoints) says.
pub(crate) fn endpoints<S, A, M>(stores: M) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store + Send + Sync + 'static,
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
                            Endpoint::Object,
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
async fn settings_of<S: Store, A: access::Store>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: String,
    headers: HeaderMap,
) -> Response {
    let work = async {
        let (_, stores) = entered(stores, &org, &headers).await?;
        // The token was held to `org`, so it is an organisation's id.
        let organisation = org.parse().map_err(Box::<Refusal>::new)?;
        Ok::<_, Stop>(settings(&stores.board, &organisation).await?)
    };
    match work.await {
        Ok(object) => answered("settings", object),
        Err(stop) => refused("settings", Endpoint::Object, stop),
    }
}
