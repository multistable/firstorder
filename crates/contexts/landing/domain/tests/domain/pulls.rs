// SPDX-License-Identifier: Apache-2.0
//! Law 4's first clause: a change's pulls are distinct, so the maker of its pulls refuses one named twice.

use firstorder_landing_domain::{NamedTwice, Pulls};
use serde_json::json;

use crate::fixtures::{number, pull};

/// The repository of the pulls.
const SITE: &str = "multistable/site";

/// A change that names one pull twice is refused before any rule reads it: read twice, alike or not, in either order, or read and unread.
///
/// Scenario: the pulls of a change are made from pull 3 read twice alike; from pull 3 read as a draft and as a fork, in each order, beside pull 4; and from pull 3 read and unread.
///
/// Expected behavior:
/// - each is refused, naming pull 3;
/// - pulls 3 and 4, each read once, are made.
#[test]
fn a_pull_named_twice_is_refused_before_any_rule_reads_it() {
    let draft = pull(SITE, 3, "open", &json!({"draft": true}));
    let fork = pull(SITE, 3, "open", &json!({"fork": true}));
    let four = pull(SITE, 4, "merged", &json!({}));
    let twice = Err(NamedTwice {
        pull: number(SITE, 3),
    });

    assert_eq!(
        Pulls::new(vec![draft.clone(), draft.clone()], vec![]),
        twice
    );
    assert_eq!(
        Pulls::new(vec![draft.clone(), four.clone(), fork.clone()], vec![]),
        twice
    );
    assert_eq!(
        Pulls::new(vec![fork, four.clone(), draft.clone()], vec![]),
        twice
    );
    assert_eq!(
        Pulls::new(vec![draft.clone()], vec![number(SITE, 3)]),
        twice
    );
    assert!(Pulls::new(vec![draft, four], vec![]).is_ok());
}
