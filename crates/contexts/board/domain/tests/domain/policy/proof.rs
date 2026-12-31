// SPDX-License-Identifier: Apache-2.0
//! Law 18's clause on the check `proof`: no tag requires it, since no check is named so.

use firstorder_board_domain::policy::problems;
use wire::board::Stage;
use wire::policy::{Policy, Requirement};
use wire::{Location, Problem, Sample};

use super::paused::problem_of;
use super::tag;

/// Returns the requirement of the check `name` before `before`.
fn check(name: &str, before: Stage) -> Requirement {
    Requirement::Check {
        check: name.parse().unwrap(),
        before,
    }
}

/// Returns the problem of the tag `id` whose requirement at `index` is of the check `proof`.
fn requiring(id: &str, index: &str) -> Problem {
    problem_of(
        id,
        &["require", index, "check"],
        &format!(
            "The tag `{id}` requires the check `proof`, and no check is named `proof`, so that nobody could set it: require a check of another name, or take the requirement out. What ran on a card's change is said by the command `proof`, which holds up no stage."
        ),
    )
}

/// A tag that requires the check `proof` is a problem at that check, whichever stage it holds up, after the problems of `paused` and before the zone's: nobody could set a check of the name. A status of the name is landing's, and none of the board's.
///
/// Scenario: in the sample policy, whose zone is then `Mars/Olympus` and whose tag `paused` is gone, `good-first` requires the status `proof` of `acme/app` and then the check `proof`, each before a merge; and `channel-night` requires the check `proof` before a build, then `design`, and then `proof` before done.
///
/// Expected behavior:
/// - the problem of `paused` is first;
/// - then `channel-night`'s first requirement and its third, and then `good-first`'s second, each at its `check` in `tags.toml`, by a sentence that says that no check is named `proof`, and what to do;
/// - the zone's is last.
#[test]
fn a_tag_that_requires_the_check_proof_is_a_problem_at_its_requirement() {
    let mut policy = Policy::samples().remove(0);
    policy.settings.zone = Some("Mars/Olympus".to_owned());
    policy.tags.tag.remove(&tag("paused"));
    let tags = &mut policy.tags.tag;
    tags.get_mut(&tag("good-first")).unwrap().require = vec![
        Requirement::Status {
            status: "proof".parse().unwrap(),
            repository: Some("acme/app".parse().unwrap()),
            before: Stage::Merge,
        },
        check("proof", Stage::Merge),
    ];
    tags.get_mut(&tag("channel-night")).unwrap().require = vec![
        check("proof", Stage::Build),
        check("design", Stage::Merge),
        check("proof", Stage::Done),
    ];

    let mut found = problems(&policy);

    let zone = found.pop().unwrap();
    let paused = found.remove(0);
    assert_eq!(
        found,
        [
            requiring("channel-night", "0"),
            requiring("channel-night", "2"),
            requiring("good-first", "1"),
        ]
    );
    assert_eq!(
        [paused.location, zone.location],
        [
            Location::value(&["tag", "paused"]),
            Location::value(&["zone"]),
        ]
    );
}
