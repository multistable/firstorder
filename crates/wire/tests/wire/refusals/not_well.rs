// SPDX-License-Identifier: Apache-2.0
//! The refusals of `doctor` that hold what it found, `not_well` and that of a check that read nothing, `away` or of the code that the check met, each written as the contract of `doctor` says.

use firstorder_wire::{Code, Doctor, Envelope, Refusal, Sample};
use serde_json::{Value, json};

use crate::contracts::{DOCTOR, admits, schema};

/// What `doctor` found is written one way wherever it stands: as its result, and as the details of each refusal; and an `away` that holds no check keeps its own.
///
/// Scenario: each sample of what it found is written in its answer, in `not_well`, in `away` and in `usage`, each of which is then planted with no time, with no checks, with a check of no lines and with a line of no level; `not_well` is planted with no details; `away` is written with the details of a call, its status; and each is given a level and a field that no program knows.
///
/// Expected behavior:
/// - each is admitted as it was written, and with what is newer, and so is the `away` of a call;
/// - each planted value is refused.
#[test]
fn what_doctor_found_is_written_one_way_wherever_it_stands() {
    let contract = schema(DOCTOR);
    let refused = |refusal: Refusal| {
        let envelope = Envelope::<Doctor>::refused("firstorder doctor", refusal, "Fix.", vec![]);
        json!(envelope)
    };
    let planted = |written: &Value, place: &str, field: &str, by: Option<Value>| {
        let mut planted = written.clone();
        let fields = planted.pointer_mut(place).unwrap().as_object_mut().unwrap();
        fields.remove(field);
        fields.extend(by.map(|by| (field.to_owned(), by)));
        planted
    };

    for found in Doctor::samples() {
        let [unwell, away, lasting] = [Code::NotWell, Code::Away, Code::Usage]
            .map(|code| refused(Refusal::new(code, "Refused.").with_shape(&found)));
        let answer = json!(Envelope::answered("firstorder doctor", found, Vec::new()));
        for (written, place) in [
            (&answer, "/result"),
            (&unwell, "/error/details"),
            (&away, "/error/details"),
            (&lasting, "/error/details"),
        ] {
            let (check, line) = (
                format!("{place}/checks/0"),
                format!("{place}/checks/0/lines/0"),
            );

            assert!(admits(&contract, written), "{written}");
            for newer in [
                planted(written, &line, "level", Some(json!("newer"))),
                planted(written, place, "newer", Some(json!(true))),
            ] {
                assert!(admits(&contract, &newer), "{newer}");
            }
            for spoilt in [
                planted(written, place, "at", None),
                planted(written, &check, "lines", None),
                planted(written, &line, "level", None),
                planted(written, place, "checks", Some(json!("none"))),
            ] {
                assert!(!admits(&contract, &spoilt), "{spoilt}");
            }
        }
        let bare = planted(&unwell, "/error", "details", None);
        assert!(!admits(&contract, &bare), "{bare}");
    }
    let call = Refusal::new(Code::Away, "Refused.").with_shape(&json!({"status": 502}));
    let call = refused(call);
    assert!(admits(&contract, &call), "{call}");
}
