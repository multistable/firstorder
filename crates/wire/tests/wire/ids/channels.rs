// SPDX-License-Identifier: Apache-2.0
//! A channel's id, as it is read from text and from JSON, and its schema.

use firstorder_wire::Code;
use firstorder_wire::board::ChannelId;
use serde_json::json;

use crate::contracts::{COMMANDS, admits, definition, schema};

/// A channel's id is a slug of 1 to 63 characters that ends with a letter or a digit, and nothing else, and its schema admits exactly what is read.
///
/// Scenario: an id is read from `direct`, from one letter, from letters, digits and hyphens, and from 63 letters, as text and as JSON; then from the empty text, a capital, a digit first, a hyphen last, a space, an underscore and 64 letters; and the schema of an id, as the commands' contract publishes it, is asked of each.
///
/// Expected behavior:
/// - each of the first is read, written back as it was, and admitted;
/// - each of the rest is refused `bad_ref`, with the sentence that names it and says what an id is; refused from JSON; and not admitted;
/// - the channel that each board has is `direct`.
#[test]
fn a_channels_id_is_a_slug_and_its_schema_admits_what_is_read() {
    let schema = definition(&schema(COMMANDS), "ChannelId");
    let longest = "a".repeat(63);
    let past = "a".repeat(64);

    for text in ["direct", "a", "ci-alerts-2", &longest] {
        let id: ChannelId = text.parse().unwrap();
        assert_eq!(id.as_str(), text);
        assert_eq!(id.to_string(), text);
        assert_eq!(serde_json::to_value(&id).unwrap(), json!(text));
        assert_eq!(
            serde_json::from_value::<ChannelId>(json!(text)).unwrap(),
            id
        );
        assert!(admits(&schema, &json!(text)), "{text}");
    }
    for text in ["", "Direct", "2nd", "ci-", "ci alerts", "ci_alerts", &past] {
        let refusal = text.parse::<ChannelId>().unwrap_err();
        assert_eq!(refusal.code(), Code::BadRef, "{text}");
        assert_eq!(
            refusal.to_string(),
            format!(
                "`{text}` is no channel's id: an id is a lower-case letter, then lower-case letters, digits and hyphens, the last a letter or a digit, 63 characters at most."
            )
        );
        assert!(
            serde_json::from_value::<ChannelId>(json!(text)).is_err(),
            "{text}"
        );
        assert!(!admits(&schema, &json!(text)), "{text}");
    }
    assert_eq!(ChannelId::direct().as_str(), "direct");
}
