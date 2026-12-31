// SPDX-License-Identifier: Apache-2.0
//! A browser's sign-in: whose it is, what the browser holds of it and what the program keeps, and how long it lasts.

use firstorder_access_domain::sign_in::{
    Binding, Member, NotDrawn, SignIn, SignInSecret, Use, admit,
};

use crate::checks::{actor, organisation};
use crate::sign_in_claims::{address, judged, right};
use crate::sign_in_requests::{COUNTED, after, asked, own};
use crate::tokens::{counted, hexadecimal};

/// A sign-in is made for whoever was admitted, holds its secret by the digest alone, and neither its `Debug` nor the secret's writes it.
///
/// Scenario: the member numbered 2, who is bound to the identity that the tests' claims prove, is admitted, and a browser's sign-in is made for them from the bytes 0 to 31. The characters and the digest that the test writes were worked out apart from the code of the program.
///
/// Expected behavior:
/// - it is of the member numbered 2, and its secret is the 43 characters of the bytes;
/// - it holds the sha256 of those characters, `ea866a75…afffd0`, and so does the secret's own digest;
/// - the secret's `Debug` is `SignInSecret(…)`, and the sign-in's does not hold the characters;
/// - it lasts 43,200 seconds unused and 2,592,000 in all, and a use is written 60 seconds after the one before.
#[test]
fn a_sign_in_is_made_for_whoever_was_admitted_and_its_secret_is_not_written_by_debug() {
    let asked = asked();
    let returned = asked
        .request
        .returned(Use::Unused, &own(&asked), after(60))
        .unwrap();
    let proven = judged(right()).unwrap();
    let theirs = Member {
        actor: actor(2),
        address: address("someone@example.com"),
        binding: Binding::Bound(proven.identity().clone()),
    };
    let admitted = admit(&proven, &returned, &[theirs], after(60)).unwrap();

    let (sign_in, secret) = SignIn::made(&counted(), &admitted);

    assert_eq!(sign_in.member(), actor(2));
    assert_eq!(secret.written(), COUNTED);
    assert_eq!(
        hexadecimal(sign_in.secret().bytes()),
        "ea866a757e4c38babfa8127cbe9a409d3e1f93a00ff1488ff735fcf917afffd0"
    );
    assert_eq!(secret.digest(), sign_in.secret());
    assert_eq!(format!("{secret:?}"), "SignInSecret(…)");
    assert!(!format!("{sign_in:?}").contains(COUNTED));
    assert_eq!(SignIn::LASTS_UNUSED, 43_200);
    assert_eq!(SignIn::LASTS, 2_592_000);
    assert_eq!(SignIn::RENEWED_AFTER, 60);
}

/// The secret of a sign-in reads back from its own text, and a text of any other form is read as none.
///
/// Scenario: the characters of the bytes 0 to 31 are read as a secret, as a browser brings it back; then the same with one character fewer, with one more, and with one outside the URL-safe alphabet.
///
/// Expected behavior:
/// - the secret is written as it was read;
/// - each of the other three is `NotDrawn`.
#[test]
fn a_sign_ins_secret_reads_back_from_its_own_form_alone() {
    let short = COUNTED.get(1..).unwrap();

    assert_eq!(SignInSecret::read(COUNTED).unwrap().written(), COUNTED);
    for text in [short.to_owned(), format!("{COUNTED}A"), format!("{short}+")] {
        assert_eq!(SignInSecret::read(&text), Err(NotDrawn), "{text}");
    }
}

/// What a browser holds of its sign-in names the organisation before the secret, so that whoever reads it knows whose store to ask, and a text of any other form names none.
///
/// Scenario: a secret of 43 characters, two of them underscores, is written for the organisation `acme`, and read back; then a text with no organisation is read, one whose organisation is no id, one whose secret is a character short, and one with no underscore.
///
/// Expected behavior:
/// - it is written as `acme`, an underscore and the 43 characters, and is read back as the two;
/// - each of the other four is `NotDrawn`.
#[test]
fn what_a_browser_holds_of_its_sign_in_names_its_organisation() {
    let characters = format!("_{}_", "a".repeat(41));
    let secret = SignInSecret::read(&characters).unwrap();
    let acme = organisation("acme");

    let held = secret.beside(&acme);

    assert_eq!(held, format!("acme_{characters}"));
    assert_eq!(SignInSecret::read_beside(&held), Ok((acme, secret)));
    for text in [
        format!("_{characters}"),
        format!("No Id_{characters}"),
        format!("acme_{}", "a".repeat(42)),
        "a".repeat(48),
    ] {
        assert_eq!(SignInSecret::read_beside(&text), Err(NotDrawn), "{text}");
    }
}
