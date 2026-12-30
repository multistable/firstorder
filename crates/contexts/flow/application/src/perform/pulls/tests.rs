// SPDX-License-Identifier: Apache-2.0
//! When the forge's rest ends. The whole of a reading, over its stores and a forge, is the host's engine tests'.

use serde_json::json;
use wire::Time;

use super::{Failed, REST_SECONDS, rest_until};

/// Returns the instant `seconds` after the start of 2027.
fn at(seconds: u32) -> Time {
    let first: Time = serde_json::from_value(json!("2027-01-01T00:00:00Z")).unwrap();
    first.plus_seconds(seconds)
}

/// The rest ends when the forge said that it takes questions again, where it said, and else [`REST_SECONDS`] after the asking.
///
/// Scenario: for each reading that the forge itself failed, refused, limited until 30 s after the asking, limited until the asking's own time, limited until 30 s before it, unreachable and unreadable, the rest's end after an asking 60 s after the tests' first instant.
///
/// Expected behavior:
/// - a limit until 30 s after the asking ends at that time; a limit whose time has come or passed by the asking ends a minute after the asking, as one that named no time; refused, unreachable and unreadable each end a minute after the asking.
#[test]
fn the_rest_ends_when_the_forge_named_or_a_minute_after_the_asking() {
    let asked = at(60);
    let table = [
        (Failed::Refused, at(120)),
        (Failed::Limited { until: at(90) }, at(90)),
        (Failed::Limited { until: at(60) }, at(120)),
        (Failed::Limited { until: at(30) }, at(120)),
        (Failed::Unreachable, at(120)),
        (Failed::Unreadable, at(120)),
    ];

    for (failed, ends) in table {
        assert_eq!(rest_until(failed, asked), ends, "{failed:?}");
    }
    assert_eq!(REST_SECONDS, 60);
}
