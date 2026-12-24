// SPDX-License-Identifier: Apache-2.0
//! Law 16's sign-off for a pull whose list of files is not known: no file lifts it, since a lift names a touch that a file shows.

use firstorder_landing_domain::{Protected, SignOff, Touch, Touched};
use serde_json::json;

use super::super::{CORE, both, may_merge, waits};
use super::{judged, modified, sign_off, touching};
use crate::fixtures::number;

/// A pull whose files were not read, or that the forge listed only in part, owes its sign-off for its list whatever its repository's file lifts, since a lift names a touch that a file shows; a file that the forge listed and did not show is lifted by `unshown`, as before.
///
/// Scenario: `multistable/firstorder`'s pull, whose `ci-ok` passed, has its files not read; then listed in part, as `src/a.rs` modified with nothing to show. Each is judged with nothing lifted, with `unshown` lifted, and with every touch lifted, by its repository's file. Then its files are listed whole, as `src/b.rs` modified with its part of the patch left out, and `unshown` is lifted.
///
/// Expected behavior:
/// - each of the six waits on its sign-off for the pull's list, and for nothing else;
/// - the pull whose one listed file is not shown, with `unshown` lifted, may merge.
#[test]
fn a_list_of_files_not_read_or_listed_in_part_owes_its_sign_off_whatever_is_lifted() {
    let every: &[Touch] = &[
        Touch::Dependencies,
        Touch::Build,
        Touch::Ci,
        Touch::Agent,
        Touch::Guides,
        Touch::Tests,
        Touch::Binary,
        Touch::Hidden,
        Touch::Unshown,
    ];
    let unshown: &[Touch] = &[Touch::Unshown];
    let lists = [
        ("not read", json!({"files": null})),
        (
            "listed in part",
            json!({"files": {"listed": [modified("src/a.rs")], "whole": false}}),
        ),
    ];
    let unlisted = waits(vec![sign_off(vec![Protected {
        pull: number(CORE, 1),
        touched: Touched::Unlisted,
    }])]);

    for (list, files) in lists {
        let read = touching(CORE, 1, &json!([]), &files);
        for (lifts, lifted) in [
            ("nothing", &[][..]),
            ("unshown", unshown),
            ("every touch", every),
        ] {
            assert_eq!(
                judged(
                    std::slice::from_ref(&read),
                    &[],
                    &both(),
                    &[],
                    SignOff::NotGiven,
                    &[(CORE, lifted)],
                ),
                unlisted,
                "{list}, {lifts} lifted"
            );
        }
    }
    let not_shown = touching(
        CORE,
        1,
        &json!([{"path": "src/b.rs", "edit": "modified"}]),
        &json!({}),
    );
    assert_eq!(
        judged(
            &[not_shown],
            &[],
            &both(),
            &[],
            SignOff::NotGiven,
            &[(CORE, unshown)]
        ),
        may_merge(CORE, 1, Vec::new())
    );
}
