// SPDX-License-Identifier: Apache-2.0
//! The token that the forge is asked with: refused where no header can carry it, sent nowhere that it could be read on the way, and never written.

use firstorder_landing_infrastructure::{ADDRESS, GitHub, Unbuilt};
use landing_ports::Forge;
use outward::{Outward, TestServer};

use crate::stand_in::{GITHUB, answers, pull};

/// Returns what asks a stand-in that is not there, for a forge that is made and asked nothing.
fn nobody() -> Outward {
    TestServer::start(Vec::new(), None).unwrap().1
}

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
        let refused = GitHub::new(nobody(), GITHUB, Some(token.clone())).unwrap_err();

        assert_eq!(refused, Unbuilt::Token, "{token:?}");
        assert!(!refused.to_string().contains("made-up"), "{refused}");
        assert!(!format!("{refused:?}").contains("made-up"), "{refused:?}");
    }
    assert!(GitHub::new(nobody(), GITHUB, Some(made_up.to_owned())).is_ok());
}

/// The forge is made at no address where the token could be read on the way, nor at one that names a user, nor at what is no address.
///
/// Scenario: the forge is made with a made-up token at a name asked in the clear, at an address of a network asked in the clear, at an address of `https` that names a user, at a name with no scheme, and at a text that is no address; then at GitHub's own address.
///
/// Expected behavior:
/// - each of the first five is refused, and the refusal says which addresses may be asked and writes neither the token nor the address;
/// - GitHub's own address makes the forge.
#[tokio::test]
async fn an_address_where_the_token_could_be_read_on_the_way_is_refused() {
    let token = || Some("made-up-token-0000".to_owned());

    for address in [
        "http://forge.example",
        "http://192.0.2.1",
        "https://someone@forge.example",
        "forge.example",
        "no address",
    ] {
        let refused = GitHub::new(nobody(), address, token()).unwrap_err();

        assert_eq!(
            refused.to_string(),
            "GitHub's client could not be made: its address is none of https, nor of http at a loopback address, written as an address, or it names a user",
            "{address}"
        );
    }
    assert!(GitHub::new(nobody(), ADDRESS, token()).is_ok());
}

/// Each question says which account asks, which program, and which version of GitHub's REST API it reads, and the forge's `Debug` does not write the token.
///
/// Scenario: a forge with a made-up token asks a stand-in for one pull; then the forge is written by its `Debug`.
///
/// Expected behavior:
/// - the stand-in heard the token as a bearer's, `firstorder` as the user agent, and the version `2022-11-28`;
/// - the `Debug` holds nothing of the token.
#[tokio::test]
async fn a_question_carries_the_token_and_the_forge_never_writes_it() {
    let missing = answers("404 Not Found", "", "{}");
    let (mut server, outward) = TestServer::start(vec![missing], None).unwrap();
    let token = Some("made-up-token-0000".to_owned());
    let forge = GitHub::new(outward, GITHUB, token).unwrap();

    forge.read(&[pull(1)]).await;

    let heard = server.heard();
    for header in [
        "authorization: Bearer made-up-token-0000",
        "user-agent: firstorder",
        "x-github-api-version: 2022-11-28",
    ] {
        assert_eq!(
            heard[0].lines().filter(|line| *line == header).count(),
            1,
            "{header}"
        );
    }
    assert!(!format!("{forge:?}").contains("made-up"), "{forge:?}");
}
