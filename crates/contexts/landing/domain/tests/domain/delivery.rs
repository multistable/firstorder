// SPDX-License-Identifier: Apache-2.0
//! The names of a delivery (of the forge), as `docs/spec/landing.md` states them.

use firstorder_landing_domain::{DeliveryId, EnvironmentName, EventName, InstallationId};

/// A delivery's id, its event's name and an environment's name are each any text but the empty one, kept as it is written, and an installation's number is kept as it is.
///
/// Scenario: an id, an event's name and an environment's name are each read from the empty text, and from a text that the program knows nothing of, with a capital and a space in it; an installation is numbered 0 and by the greatest number that 64 bits hold.
///
/// Expected behavior:
/// - the empty text is no id, no event's name and no environment's name;
/// - the other text is each, and is given back character by character;
/// - each installation gives its number back.
#[test]
fn an_id_and_an_events_name_are_any_text_but_the_empty_one() {
    let text = "An invented_text";

    assert_eq!(DeliveryId::read(""), None);
    assert_eq!(EventName::read(""), None);
    assert_eq!(EnvironmentName::read(""), None);
    assert_eq!(DeliveryId::read(text).unwrap().as_str(), text);
    assert_eq!(EventName::read(text).unwrap().as_str(), text);
    assert_eq!(EnvironmentName::read(text).unwrap().as_str(), text);
    for number in [0, u64::MAX] {
        assert_eq!(InstallationId::numbered(number).get(), number);
    }
}
