// SPDX-License-Identifier: Apache-2.0
//! A delivery (of the forge) as GitHub sends one, signed with the secret that its app and the program share: written once here and reached by the tests of the endpoint over the program's own stores and by the built program's.

use ring::hmac;

/// The secret that the app and the program share in the tests: words with a space at each end, so that a program that trimmed the text would hold another.
pub(crate) const SHARED: &str = " told to both alone ";

/// A header of a request, by its name and its value.
pub(crate) type Header = (&'static str, String);

/// Returns the header by which GitHub signs `body` with `secret`.
pub(crate) fn signature(secret: &str, body: &str) -> Header {
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    let signed = hex::encode(hmac::sign(&key, body.as_bytes()));
    ("X-Hub-Signature-256", format!("sha256={signed}"))
}

/// Returns the headers by which GitHub says which delivery it sends: `id`, of the event `event`.
pub(crate) fn named(id: &str, event: &str) -> Vec<Header> {
    vec![
        ("X-GitHub-Delivery", id.to_owned()),
        ("X-GitHub-Event", event.to_owned()),
    ]
}

/// Returns the headers that GitHub sends beside `body`, that of the delivery `id` of the event `event`, which it signs with [`SHARED`].
pub(crate) fn heading(id: &str, event: &str, body: &str) -> Vec<Header> {
    let mut headers = named(id, event);
    headers.push(signature(SHARED, body));
    headers
}
