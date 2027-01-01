// SPDX-License-Identifier: Apache-2.0
//! The pull that a delivery (of the forge) is heard to be of, over the stand-in for the forge.

use firstorder_landing_application::testing::{Scripted, pull};
use firstorder_landing_application::{Heard, Landing};
use landing_domain::{InstallationAct, InstallationId, Said};
use wire::landing::{Account, DeliveryArrival, PullRef};

/// Returns a delivery of the event `event` whose body is `body`.
fn delivery(event: &str, body: &str) -> DeliveryArrival {
    DeliveryArrival {
        event: event.parse().unwrap(),
        body: body.to_owned(),
    }
}

/// A delivery is heard as the pull that something was done to, as one that names none, or as one whose body could not be read; and the forge is asked nothing.
///
/// Scenario: a stand-in is scripted so that one body says a comment on pull 2, one that an installation was removed, and one that the program does not read what was done. Landing hears a delivery of each, and one whose body the stand-in reads nothing of.
///
/// Expected behavior:
/// - the first is heard as pull 2;
/// - the second and the third are heard as naming no pull;
/// - the last is heard as one whose body could not be read, for no field, since the stand-in takes it for no JSON object;
/// - the forge was asked for no pull.
#[test]
fn a_delivery_is_heard_as_the_pull_that_it_names_or_as_none() {
    let mut forge = Scripted::default();
    forge.script_delivery(
        "a comment",
        Said::Comment {
            pull: pull(2),
            by: Some(Account::Person("ada".parse().unwrap())),
        },
    );
    forge.script_delivery(
        "a removal",
        Said::Installation {
            installation: InstallationId::numbered(7),
            act: InstallationAct::Removed,
        },
    );
    forge.script_delivery(
        "a label",
        Said::Unread {
            event: "pull_request".parse().unwrap(),
            action: Some("labeled".to_owned()),
        },
    );
    let landing = Landing::new(forge.clone());
    let hear = |event, body| landing.hear(&delivery(event, body));

    assert_eq!(hear("issue_comment", "a comment"), Heard::Pull(pull(2)));
    assert_eq!(hear("installation", "a removal"), Heard::NoPull);
    assert_eq!(hear("pull_request", "a label"), Heard::NoPull);
    let unreadable = Heard::Unreadable { field: None };
    assert_eq!(hear("pull_request", "another"), unreadable);
    assert_eq!(forge.asked(), Vec::<Vec<PullRef>>::new());
}
