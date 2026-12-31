// SPDX-License-Identifier: Apache-2.0
//! The one answer of the program to a path or a method that no endpoint holds, whichever context's paths it is near.

use axum::http::{Method, Uri};
use axum::response::Response;
use wire::endpoints::declared;

/// Answers a path or a method that no endpoint holds: `bad_request`, with each address that the table of the endpoints declares.
pub(super) async fn nowhere(method: Method, uri: Uri) -> Response {
    firstorder_http::nowhere(&method, &uri, &fix())
}

/// Returns the fix, which names each address of the table once, in the table's order: every command on a card has one.
fn fix() -> String {
    let mut addresses: Vec<String> = declared()
        .map(|endpoint| format!("`{}`", endpoint.address))
        .collect();
    addresses.dedup();
    let last = addresses.pop().unwrap_or_default();
    format!(
        "Send one of the endpoints: {} and {last}.",
        addresses.join(", ")
    )
}
