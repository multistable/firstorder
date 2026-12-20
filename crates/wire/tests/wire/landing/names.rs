// SPDX-License-Identifier: Apache-2.0
//! The names that a pull as read is written in, as each is read from text.

use firstorder_wire::Code;
use firstorder_wire::landing::{Commit, PullNumber, RepositoryName};
use serde_json::json;

/// A repository is named `owner/name`: two parts, neither empty, with no space and no other `/`; a pull's number is never 0.
///
/// Scenario: a repository's name is read from `multistable/firstorder`, and from `firstorder`, `multistable/firstorder/main`, `/firstorder`, `multistable/`, `multi stable/firstorder` and the empty text; a pull's number is read from 1 and from 0.
///
/// Expected behavior:
/// - `multistable/firstorder` is read as written, and each other name is refused with `bad_ref`, from text and from JSON;
/// - the number 1 is read, and 0 is refused.
#[test]
fn a_repository_is_an_owner_and_a_name() {
    assert_eq!(
        "multistable/firstorder"
            .parse::<RepositoryName>()
            .unwrap()
            .as_str(),
        "multistable/firstorder"
    );
    for name in [
        "firstorder",
        "multistable/firstorder/main",
        "/firstorder",
        "multistable/",
        "multi stable/firstorder",
        "",
    ] {
        assert_eq!(
            name.parse::<RepositoryName>().unwrap_err().code(),
            Code::BadRef,
            "{name}"
        );
        assert!(serde_json::from_value::<RepositoryName>(json!(name)).is_err());
    }
    assert_eq!(
        serde_json::from_value::<PullNumber>(json!(1))
            .unwrap()
            .get(),
        1
    );
    assert!(serde_json::from_value::<PullNumber>(json!(0)).is_err());
}

/// A commit is named by its id, forty lowercase hexadecimal digits, and by nothing else.
///
/// Scenario: a commit is read from forty lowercase hexadecimal digits; then from thirty-nine and from forty-one of them, from forty with one capital, from forty with one letter past `f`, and from the empty text.
///
/// Expected behavior:
/// - the forty digits are read as written;
/// - each other text is refused with `bad_ref`, from text and from JSON.
#[test]
fn a_commit_is_forty_lowercase_hexadecimal_digits() {
    let id = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

    assert_eq!(id.parse::<Commit>().unwrap().as_str(), id);
    for text in [
        id.trim_start_matches('4'),
        &format!("{id}0"),
        &id.replacen('b', "B", 1),
        &id.replacen('b', "g", 1),
        "",
    ] {
        assert_eq!(
            text.parse::<Commit>().unwrap_err().code(),
            Code::BadRef,
            "{text}"
        );
        assert!(serde_json::from_value::<Commit>(json!(text)).is_err());
    }
}
