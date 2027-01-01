// SPDX-License-Identifier: Apache-2.0
//! The names of a delivery (of the forge), as `docs/spec/landing.md` states them, and the pull that what it says names.

use firstorder_landing_domain::{
    DeliveryId, EnvironmentName, InstallationAct, InstallationId, PullAct, PushAct, PushedTo,
    ReviewAct, Said, ThreadAct,
};
use wire::landing::{Account, PullRef, StatusState};

/// A delivery's id and an environment's name are each any text but the empty one, kept as it is written, and an installation's number is kept as it is.
///
/// Scenario: an id and an environment's name are each read from the empty text, and from a text that the program knows nothing of, with a capital and a space in it; an installation is numbered 0 and by the greatest number that 64 bits hold.
///
/// Expected behavior:
/// - the empty text is no id and no environment's name;
/// - the other text is each, and is given back character by character;
/// - each installation gives its number back.
#[test]
fn an_id_and_an_environments_name_are_any_text_but_the_empty_one() {
    let text = "An invented_text";

    assert_eq!(DeliveryId::read(""), None);
    assert_eq!(EnvironmentName::read(""), None);
    assert_eq!(DeliveryId::read(text).unwrap().as_str(), text);
    assert_eq!(EnvironmentName::read(text).unwrap().as_str(), text);
    for number in [0, u64::MAX] {
        assert_eq!(InstallationId::numbered(number).get(), number);
    }
}

/// A delivery names the pull that something was done to, whether to it, to a review or a thread of it or in a comment on it, and none where it says a named status, a push, a deployment, an installation or nothing that the program reads.
///
/// Scenario: each thing that a delivery may say is asked for its pull: of pull 12, that it was updated, that a review of it was given, a comment on it, and that a thread of it was resolved; and, in the same repository, a named status, a push, a deployment and an event that is not read, with an installation that was removed.
///
/// Expected behavior:
/// - the first four name pull 12;
/// - the other five name none.
#[test]
fn what_a_delivery_says_names_the_pull_that_something_was_done_to() {
    let pull: PullRef = "multistable/firstorder#12".parse().unwrap();
    let repository = || pull.repository.clone();
    let commit = || "4b825dc642cb6eb9a060e54bf8d69288fbee4904".parse().unwrap();
    let by = || Some(Account::Person("ada".parse().unwrap()));
    let named = [
        Said::Pull {
            pull: pull.clone(),
            latest: Some(commit()),
            act: PullAct::Updated,
        },
        Said::Review {
            pull: pull.clone(),
            by: by(),
            act: ReviewAct::Given,
        },
        Said::Comment {
            pull: pull.clone(),
            by: by(),
        },
        Said::Thread {
            pull: pull.clone(),
            by: by(),
            act: ThreadAct::Resolved,
        },
    ];
    let unnamed = [
        Said::Status {
            repository: repository(),
            commit: commit(),
            name: "tests".parse().unwrap(),
            state: StatusState::Passed.into(),
        },
        Said::Push {
            repository: repository(),
            to: PushedTo::Branch("reminder".parse().unwrap()),
            act: PushAct::Made { at: commit() },
            by: by(),
        },
        Said::Deployment {
            repository: repository(),
            environment: EnvironmentName::read("staging").unwrap(),
            commit: commit(),
            state: StatusState::Passed.into(),
        },
        Said::Installation {
            installation: InstallationId::numbered(7),
            act: InstallationAct::Removed,
        },
        Said::Unread {
            event: "star".parse().unwrap(),
            action: None,
        },
    ];

    for said in named {
        assert_eq!(said.pull(), Some(&pull), "{said:?}");
    }
    for said in unnamed {
        assert_eq!(said.pull(), None, "{said:?}");
    }
}
