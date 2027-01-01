// SPDX-License-Identifier: Apache-2.0
//! What is asked of a field that the program does not read, against law 18 of `docs/spec/landing.md`.

use firstorder_landing_infrastructure::deliveries::envelope;
use landing_domain::{Envelope, InstallationId};
use landing_ports::Unreadable;

use super::heading;

/// A field that the program does not read is passed over, in whatever form it stands, so long as it is JSON.
///
/// Scenario: a body that names an installation and a repository holds, before them, a field that the program does not read, which is in turn two hundred lists, each inside the one before, and a number greater than any that a field that is read could hold; and then a text that does not end, a word that is no JSON, a list that is closed as an object, and nothing at all.
///
/// Expected behavior:
/// - the first two are each the envelope with that installation and that repository;
/// - each other is refused `NoObject`.
#[test]
fn a_field_that_is_passed_over_is_json_and_nobody_asks_more_of_it() {
    let nested = format!("{}{}", "[".repeat(200), "]".repeat(200));
    let whole = Ok(Envelope {
        heading: heading(),
        installation: Some(InstallationId::numbered(43)),
        repository: Some("invented-owner/invented-repository".parse().unwrap()),
    });
    let refused = Err(Unreadable::NoObject);

    for (value, expected) in [
        (nested.as_str(), &whole),
        ("1e999", &whole),
        (r#""invented"#, &refused),
        ("invented", &refused),
        ("[1}", &refused),
        ("", &refused),
    ] {
        let body = format!(
            r#"{{"commits": {value}, "installation": {{"id": 43}}, "repository": {{"full_name": "invented-owner/invented-repository"}}}}"#
        );

        assert_eq!(&envelope(heading(), body.as_bytes()), expected, "{body}");
    }
}
