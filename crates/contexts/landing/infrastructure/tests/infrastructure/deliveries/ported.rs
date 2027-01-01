// SPDX-License-Identifier: Apache-2.0
//! The secret as landing's port of the forge's deliveries, against law 18 of `docs/spec/landing.md`: what whoever takes a delivery in holds of it.

use firstorder_landing_infrastructure::deliveries::{envelope, said};
use landing_ports::{Deliveries as _, Unreadable, Unverified};
use serde_json::json;

use super::bodies::{body, event};
use super::{BODY, SECRET, SIGNATURE, heading, secret, signed};

/// By the port, whoever holds the secret tells the forge's deliveries from anyone else's under that secret and no other, and reads each as the adapter's own functions do.
///
/// Scenario: the delivery that the test case signs is proven by the port under its key, and under another secret; then the body of a pull's event, which names an installation, and a body that is no JSON object, are each read by the port into an envelope and into what they say.
///
/// Expected behavior:
/// - under its key it gives its heading, and under the other it is refused `Mismatched`;
/// - each body is read as `envelope` and `said` read it, the last refused `NoObject` by both.
#[test]
fn whoever_holds_the_secret_takes_the_forges_deliveries_in() {
    let own = secret(SECRET);
    let name = event("pull_request");
    let mut pull = body("pull_request");
    pull["installation"] = json!({"id": 7});

    assert_eq!(own.proven(&signed(SIGNATURE), BODY), Ok(heading()));
    assert_eq!(
        secret("another").proven(&signed(SIGNATURE), BODY),
        Err(Unverified::Mismatched)
    );
    for body in [pull.to_string(), "[]".to_owned()] {
        let enveloped = own.envelope(heading(), body.as_bytes());
        let told = own.told(&name, &body);

        assert_eq!(enveloped, envelope(heading(), body.as_bytes()), "{body}");
        assert_eq!(told, said(&name, body.as_bytes()), "{body}");
    }
    assert!(own.told(&name, &pull.to_string()).is_ok());
    assert_eq!(own.told(&name, "[]"), Err(Unreadable::NoObject));
    assert_eq!(own.envelope(heading(), b"[]"), Err(Unreadable::NoObject));
}
