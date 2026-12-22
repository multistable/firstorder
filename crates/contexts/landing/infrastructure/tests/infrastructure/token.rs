// SPDX-License-Identifier: Apache-2.0
//! The token that the forge is asked with, refused where no header can carry it, and never written in the refusal.

use firstorder_landing_infrastructure::{GitHub, Unbuilt};

/// A token that holds a character that no header may hold is refused as such, before GitHub's client sees it, and the refusal writes nothing of it.
///
/// Scenario: the forge is made at a stand-in's address with a made-up token followed by a carriage return, as a file saved with CR LF line ends gives it; then with a line feed inside it; then with the delete character; then with the made-up token alone.
///
/// Expected behavior:
/// - each of the first three is refused `Unbuilt::Token`, with no panic, and neither its text nor its `Debug` holds the made-up token;
/// - the made-up token alone makes the forge.
#[tokio::test]
async fn a_token_that_no_header_can_carry_is_refused_and_not_written() {
    let made_up = "made-up-token-0000";

    for token in [
        format!("{made_up}\r"),
        "made-up\ntoken-0000".to_owned(),
        format!("{made_up}\u{7f}"),
    ] {
        let refused = GitHub::new("http://127.0.0.1:1", Some(token.clone())).unwrap_err();

        assert_eq!(refused, Unbuilt::Token, "{token:?}");
        assert!(!refused.to_string().contains("made-up"), "{refused}");
        assert!(!format!("{refused:?}").contains("made-up"), "{refused:?}");
    }
    assert!(GitHub::new("http://127.0.0.1:1", Some(made_up.to_owned())).is_ok());
}
