// SPDX-License-Identifier: Apache-2.0
//! What `dev guards` answers: what guards each repository, written and held to its committed contract, as its result and as the details of its refusal.

use firstorder_wire::landing::Guards;
use firstorder_wire::{Code, Envelope, Refusal, Sample};
use serde_json::{Value, json};

use crate::contracts::{DEV_GUARDS, admits, schema};

/// What guards each repository is written with when it was looked at, each line with its level and its words, and with what to do where it says that.
///
/// Scenario: the sample is written: a repository of two lines, a warning and one that is not known, each with what to do, and one of one line that is well.
///
/// Expected behavior:
/// - it is written as the JSON below, and the line that is well has no `mend`.
#[test]
fn what_guards_a_repository_is_written_line_by_line() {
    let written = serde_json::to_value(&Guards::samples()[0]).unwrap();

    assert_eq!(
        written,
        json!({
            "at": "2026-12-19T08:00:00Z",
            "repositories": [
                {"repository": "acme/core", "lines": [
                    {
                        "level": "warn",
                        "says": "No rule of `main` asks for a pull request.",
                        "mend": "In a ruleset of `main`, ask for a pull request.",
                    },
                    {
                        "level": "not_known",
                        "says": "The workflows of `acme/core` are not known.",
                        "mend": "Look at them by hand.",
                    },
                ]},
                {"repository": "acme/site", "lines": [
                    {"level": "ok", "says": "`main` of `acme/site` takes changes by pull request alone."},
                ]},
            ],
        })
    );
}

/// What guards each repository is written one way where one was read, as the result, and where none was, as the details of the refusal; and a refusal that names no repository keeps its own.
///
/// Scenario: the sample is written in its answer, in `away` and in `usage`, each of which is then given a level and a field that no program knows, and then planted with no time, with no repositories, with a repository of no lines and with a line of no level; and a `usage` is written with no details.
///
/// Expected behavior:
/// - each is admitted as it was written, and with what is newer, and so is the `usage` with no details;
/// - each planted value is refused.
#[test]
fn what_guards_a_repository_is_written_one_way_wherever_it_stands() {
    let contract = schema(DEV_GUARDS);
    let found = || Guards::samples().remove(0);
    let refused = |refusal: Refusal| {
        let envelope = Envelope::<Guards>::refused("firstorder dev guards", refusal, "Do.", vec![]);
        json!(envelope)
    };
    let planted = |written: &Value, place: &str, field: &str, by: Option<Value>| {
        let mut planted = written.clone();
        let fields = planted.pointer_mut(place).unwrap().as_object_mut().unwrap();
        fields.remove(field);
        fields.extend(by.map(|by| (field.to_owned(), by)));
        planted
    };
    let [away, usage] = [Code::Away, Code::Usage]
        .map(|code| refused(Refusal::new(code, "None was read.").with_shape(&found())));
    let answered = json!(Envelope::answered("firstorder dev guards", found(), vec![]));

    for (written, place) in [
        (&answered, "/result"),
        (&away, "/error/details"),
        (&usage, "/error/details"),
    ] {
        let repository = format!("{place}/repositories/0");
        let line = format!("{repository}/lines/0");

        assert!(admits(&contract, written), "{written}");
        for newer in [
            planted(written, &line, "level", Some(json!("newer"))),
            planted(written, place, "newer", Some(json!(true))),
        ] {
            assert!(admits(&contract, &newer), "{newer}");
        }
        for spoilt in [
            planted(written, place, "at", None),
            planted(written, place, "repositories", Some(json!("none"))),
            planted(written, &repository, "lines", None),
            planted(written, &line, "level", None),
        ] {
            assert!(!admits(&contract, &spoilt), "{spoilt}");
        }
    }
    let bare = refused(Refusal::new(Code::Usage, "A word is no repository."));
    assert!(admits(&contract, &bare), "{bare}");
}
