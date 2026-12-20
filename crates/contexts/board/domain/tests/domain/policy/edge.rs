// SPDX-License-Identifier: Apache-2.0
//! Law 18: the policy's edge, which gives the board's rules the declared tags, each name of an actor turned into the id that its caller gives it.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use firstorder_board_domain::policy::declared;
use firstorder_board_domain::{Acceptance, Declared, Required, Route, Setter, TagType};
use wire::Sample;
use wire::access::Kind;
use wire::board::{ActorId, Stage, TagName};
use wire::policy::Policy;

use crate::fixtures::{ada, id};

/// Returns the name `name` of a tag.
fn tag(name: &str) -> TagName {
    name.parse().unwrap()
}

/// Returns the id that the tests' caller gives the name of an actor: ada's for her email, and 60 for the extension `night`.
fn ids(name: &str) -> ActorId {
    match name {
        "ada@example.com" => ada(),
        "night" => id(60),
        other => panic!("the sample policy names no actor `{other}`"),
    }
}

/// Each declared tag reaches the board's rules with the effects that the board judges, and each name of an actor, a lead's, a setter's and an acceptor's, becomes the id that its caller gives it.
///
/// Scenario: the sample policy's four tags are read, its tag `channel:night` also naming ada's email as a setter. That tag names the setters `kind:investigate` and `night`, leads to ada@example.com, lets `night` accept by creating, gives the type bug that waits for no yes, runs on a model of its own, holds writes, reaches `website`, and requires the check `mockups` before the brief and the status `design-review` before merge. `channel:manual` is of the group `channel` and lets an engineer accept; `product` lets no one accept; `good-first` gives no effect. The caller gives ada's email her id and `night` the id 60, and keeps each name that it is asked for.
///
/// Expected behavior:
/// - `channel:night` gives its group, its three setters, the third ada as the lead is, its route to ada with its cap of 5, its type, `night` as the one whose creating accepts, its runner as written, and the check `mockups` alone: its hold, its scope and its status are left out;
/// - `channel:manual` gives its group and an engineer's acceptance, `product` no one's, and `good-first` nothing;
/// - the names asked are ada's email and `night`, and no other.
#[test]
fn each_name_of_an_actor_becomes_the_id_that_its_caller_gives_it() {
    let mut policy = Policy::samples().remove(0);
    let night = policy.tags.tag.get_mut(&tag("channel:night")).unwrap();
    night
        .set_by
        .push("actor:ada@example.com".to_owned().try_into().unwrap());
    let runner = night.runner.clone();
    let mut asked = BTreeSet::new();

    let found = declared(&policy, |name| {
        asked.insert(name.to_owned());
        ids(name)
    });

    let none = Declared {
        group: None,
        setters: Vec::new(),
        route: None,
        card_type: None,
        acceptance: None,
        runner: None,
        requires: Vec::new(),
    };
    let channel = || Some("channel".parse().unwrap());
    let expected = BTreeMap::from([
        (
            tag("channel:manual"),
            Declared {
                group: channel(),
                acceptance: Some(Acceptance::Engineer),
                ..none.clone()
            },
        ),
        (
            tag("channel:night"),
            Declared {
                group: channel(),
                setters: vec![
                    Setter::Kind(Kind::Investigate),
                    Setter::Actor(id(60)),
                    Setter::Actor(ada()),
                ],
                route: Some(Route {
                    lead: ada(),
                    cap_per_day: NonZeroU32::new(5),
                }),
                card_type: Some(TagType {
                    is: "bug".parse().unwrap(),
                    gated: Some(false),
                }),
                acceptance: Some(Acceptance::Creator(vec![id(60)])),
                runner,
                requires: vec![Required {
                    check: "mockups".parse().unwrap(),
                    before: Stage::Brief,
                }],
            },
        ),
        (tag("good-first"), none.clone()),
        (
            tag("product"),
            Declared {
                acceptance: Some(Acceptance::Nobody),
                ..none
            },
        ),
    ]);
    assert_eq!(found, expected);
    assert_eq!(
        asked,
        BTreeSet::from(["ada@example.com".to_owned(), "night".to_owned()])
    );
}
