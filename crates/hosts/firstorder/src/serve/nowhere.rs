// SPDX-License-Identifier: Apache-2.0
//! The one answer of the program to a path or a method that no endpoint holds, whichever context's paths it is near.

use axum::body::Body;
use axum::http::{HeaderValue, Method, StatusCode, Uri, header};
use axum::response::Response;
use wire::endpoints::declared;
use wire::{Code, Envelope, Refusal};

/// Answers a path or a method that no endpoint holds: `bad_request`, with each address that the table of the endpoints declares.
pub(super) async fn nowhere(method: Method, uri: Uri) -> Response {
    let asked = format!("{method} {}", uri.path());
    let refusal = Refusal::new(Code::BadRequest, &format!("No endpoint answers `{asked}`."));
    let status =
        StatusCode::from_u16(refusal.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let envelope = Envelope::<()>::refused(&asked, refusal, &fix(), Vec::new());
    let mut response = Response::new(match serde_json::to_vec(&envelope) {
        Ok(text) => Body::from(text),
        // No envelope of a refusal fails to write; its status says the refusal still.
        Err(_) => Body::empty(),
    });
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response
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
