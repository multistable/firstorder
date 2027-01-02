// SPDX-License-Identifier: Apache-2.0
//! How an organisation stands, as it is told, against `contracts/organisation-state.json`.

use firstorder_wire::Sample;
use firstorder_wire::flow::OrganisationState;
use serde_json::{Value, json};

use crate::contracts::{ORGANISATION_STATE, admits, definition, schema};

/// How an organisation stands is one object, whose words are those of the contract, and which leaves out what does not hold: a pause where none stands, and of a pause its author's name, its reason and that the reason hides text.
///
/// Scenario: the three samples are written, checked against the object that the contract defines, and read again: an organisation that Ada paused with a reason that holds hidden text, one that somebody paused whom the policy does not list, with no reason, and one that is not paused.
///
/// Expected behavior:
/// - each is admitted, and reads back as it was;
/// - the first, the second and the third are what this test writes out.
#[test]
fn how_an_organisation_stands_leaves_out_what_does_not_hold() {
    let shape = definition(&schema(ORGANISATION_STATE), "OrganisationState");
    let samples = OrganisationState::samples();

    let written: Vec<Value> = samples
        .iter()
        .map(|state| serde_json::to_value(state).unwrap())
        .collect();

    for (state, written) in samples.iter().zip(&written) {
        assert!(admits(&shape, written), "{written}");
        assert_eq!(
            serde_json::from_value::<OrganisationState>(written.clone()).unwrap(),
            *state
        );
    }
    let since = written[0]["paused"]["since"].clone();
    let by = "00000000-0000-0000-0000-000000000005";
    assert_eq!(
        written,
        [
            json!({
                "paused": {
                    "since": since,
                    "by": by,
                    "name": "Ada",
                    "reason": "The checkout is failing.\u{e0041}",
                    "reason_hides": true,
                    "stopping": 2,
                },
                "has_repository": true,
                "had_turn": true,
            }),
            json!({
                "paused": {"since": since, "by": by, "stopping": 0},
                "has_repository": true,
                "had_turn": true,
            }),
            json!({"has_repository": false, "had_turn": false}),
        ]
    );
}
