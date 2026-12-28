// SPDX-License-Identifier: Apache-2.0
//! The refusal that the leaf of `dev read` gives of a word that names no pull. The form refuses such a word before the leaf runs, so that no line reaches it.

use serde_json::json;

use super::answer;
use crate::testing::{NoDevRead, answered_json, program, words};
use crate::words::Given;

/// A word that names no pull is refused by the leaf as the form refuses it, and neither says it back, since it may be a secret put in its place.
///
/// Scenario: the line `dev read s3cret` is answered, which the form refuses; and the leaf is handed `s3cret` as a word that the form read.
///
/// Expected behavior:
/// - the leaf's answer is the line's, whole;
/// - it is refused `usage`, with the pull under `argument` and how one is written under `written`, and holds `s3cret` nowhere.
#[test]
fn a_word_that_names_no_pull_is_refused_by_the_leaf_as_by_the_form_and_not_said_back() {
    let given = Given {
        places: vec!["s3cret"],
        ..Given::default()
    };

    let (_, line) = answered_json(&program(), &words("dev read s3cret"), std::io::empty()).unwrap();
    let leaf = json!(answer(&NoDevRead, &given));

    assert_eq!(leaf, line);
    assert_eq!(leaf["error"]["code"], "usage");
    assert_eq!(
        leaf["error"]["details"],
        json!({"argument": "pull", "written": "owner/name#number"})
    );
    assert!(!leaf.to_string().contains("s3cret"), "{leaf}");
}
