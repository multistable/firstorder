// SPDX-License-Identifier: Apache-2.0
//! The one answer of the program to a path or a method that no endpoint holds, whichever context's paths it is near.

use axum::http::{Method, Uri};
use axum::response::Response;
use firstorder_http::addresses;
use wire::endpoints::declared;

/// Answers a path or a method that no endpoint holds: `bad_request`, with each address that the table of the endpoints declares, in its order.
pub(super) async fn nowhere(method: Method, uri: Uri) -> Response {
    let fix = format!("Send one of the endpoints: {}.", addresses(declared()));
    firstorder_http::nowhere(&method, &uri, &fix)
}
