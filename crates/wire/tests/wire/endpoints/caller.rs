// SPDX-License-Identifier: Apache-2.0
//! The endpoint that tells a caller who they are, as the contract publishes it, and what its answer holds.

use firstorder_wire::Sample;
use firstorder_wire::access::CallerView;
use serde_json::{Value, json};

use super::by_people_and_automations;
use crate::contracts::{API, schema};

/// The read by which a caller is told who they are is published as one that names no organisation, asks no permission and takes nothing, and that every credential of a person or of an automation opens.
///
/// Scenario: the endpoint `GET /v1/caller` of the committed contract is read, with the document's own description.
///
/// Expected behavior:
/// - it takes no parameter and no body, is under the schemes of a laptop's token, an automation's and a browser's sign-in with no permission, and answers what the caller's contract states;
/// - its description says that the credential's own organisation is the one that it answers for, that it says nothing of anybody else, and that whoever calls asks of themselves alone;
/// - the document says that it is the one endpoint that a credential opens whose path names no organisation.
#[test]
fn the_contract_holds_the_read_of_who_calls() {
    let api = schema(API);
    let caller = &api["paths"]["/v1/caller"]["get"];
    let says = caller["description"].as_str().unwrap();
    let document = api["info"]["description"].as_str().unwrap();

    assert_eq!(caller["parameters"], json!([]));
    assert_eq!(caller.get("requestBody"), None);
    assert_eq!(caller["security"], by_people_and_automations(&[]));
    assert_eq!(
        caller["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "caller.json#/$defs/Answered"
    );
    for said in [
        "Its path names no organisation, since the credential's own is the one that it answers for.",
        "It says nothing of anybody else, and nothing of what the caller may do.",
        "Whoever calls asks of themselves alone, and it asks no permission.",
    ] {
        assert!(says.contains(said), "{says}");
    }
    assert!(
        document.contains(
            "One endpoint that a credential opens names no organisation in its path, since it answers for the credential's own."
        ),
        "{document}"
    );
}

/// What a caller is told holds the fields that the page of access lists and no other, and leaves out each that there is nothing to say of, so that a page reads the absence and no empty text.
///
/// Scenario: each sample of the answer is written: a person at a page whom the policy lists, of an organisation with a name; a guest's laptop, of one that has none; and an automation.
///
/// Expected behavior:
/// - each is what this test writes out.
#[test]
fn what_a_caller_is_told_leaves_out_what_there_is_nothing_to_say_of() {
    let told: Vec<Value> = CallerView::samples()
        .iter()
        .map(|told| json!(told))
        .collect();

    assert_eq!(
        told,
        [
            json!({
                "organisation": { "id": "acme", "name": "Acme", "zone": "Europe/London" },
                "sort": "page",
                "actor": "00000000-0000-0000-0000-000000000003",
                "name": "Ada",
                "address": "ada@example.com",
                "ends": "2026-12-19T08:00:00Z",
            }),
            json!({
                "organisation": { "id": "acme", "zone": "UTC" },
                "sort": "laptop",
                "actor": "00000000-0000-0000-0000-000000000004",
                "address": "ada@localhost",
                "ends": "2026-12-19T08:00:00Z",
            }),
            json!({
                "organisation": { "id": "acme", "zone": "UTC" },
                "sort": "automation",
                "actor": "00000000-0000-0000-0000-000000000005",
                "ends": "2026-12-19T08:00:00Z",
            }),
        ]
    );
}
