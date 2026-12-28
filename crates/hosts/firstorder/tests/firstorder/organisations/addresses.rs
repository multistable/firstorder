// SPDX-License-Identifier: Apache-2.0
//! The one rule for a person's email address, asked of the three places that hold a text to it: the chart's schema, the policy's type and the command line.

use serde_json::{Value, json};
use wire::policy::Email;

/// The schema of the chart's values, as the repository holds it.
const CHART: &str = include_str!("../../../../../../charts/firstorder/values.schema.json");

/// The chart, the policy and the command line answer alike of each text of one list, whether it is a person's email address.
///
/// Scenario: a list of texts, each with whether it is an address, is asked of what the chart's schema says of an organisation's `admin`, of the type by which a policy's address is read, and of `org create acme --admin`: five addresses, one in capitals, one with no dot in its place, one with a dot and a plus in its name and one with a letter outside ASCII among them; and texts with no `@`, with two, with nothing before it, with nothing after it, with nothing on either side, with a space before, inside and after, with a tab, with a line's end, with a control character before, inside and after, the first of them, U+0000, and the last, U+009F, among these, and the empty text.
///
/// Expected behavior:
/// - each of the three takes every address of the list;
/// - each of the three refuses every other text of it.
#[test]
fn the_chart_the_policy_and_the_command_line_take_the_same_addresses() {
    let chart: Value = serde_json::from_str(CHART).unwrap();
    let admin = chart
        .pointer("/definitions/organisation/properties/admin")
        .unwrap();
    let admin = jsonschema::options().build(admin).unwrap();

    for (text, is_address) in [
        ("ada@example.com", true),
        ("ADA@Example.com", true),
        ("ada@localhost", true),
        ("ada.l+cards@example.com", true),
        ("zo\u{eb}@example.com", true),
        ("ada", false),
        ("a@b@c", false),
        ("ada@@example.com", false),
        ("@example.com", false),
        ("ada@", false),
        ("@", false),
        (" ada@example.com", false),
        ("ada lovelace@example.com", false),
        ("ada@example.com ", false),
        ("ada@exa\tmple.com", false),
        ("ada@example.com\n", false),
        ("\0ada@example.com", false),
        ("ada\u{1f}@example.com", false),
        ("ada@\u{7f}example.com", false),
        ("ada@example.com\u{9f}", false),
        ("ada@example.com\u{85}", false),
        ("", false),
    ] {
        let line = ["org", "create", "acme", "--admin", text].map(Into::into);
        assert_eq!(
            (
                admin.is_valid(&json!(text)),
                text.parse::<Email>().is_ok(),
                cli::takes(&line)
            ),
            (is_address, is_address, is_address),
            "{text:?}: the chart, the policy, the command line"
        );
    }
}
