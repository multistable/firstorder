// SPDX-License-Identifier: Apache-2.0
//! The opening of `up`'s pages: what is kept of it and what is said, how its code reads back, whom it signs in, and what it is refused for, in order.

use firstorder_access_domain::sign_in::{NotDrawn, NotOpened, Opening, OpeningCode, Use};

use crate::checks::{actor, organisation};
use crate::sign_in_requests::{COUNTED, NINES, after};
use crate::tokens::{counted, hexadecimal};

/// Returns the opening that signs the member numbered 2 in to `acme`, made at noon, whose code is the characters of the bytes 0 to 31, and that code.
fn made() -> (Opening, OpeningCode) {
    Opening::made(&counted(), organisation("acme"), actor(2), after(0))
}

/// An opening is of one organisation, ends a minute after it was made, and says its code to nobody but whoever makes it: neither its `Debug` nor the code's writes it.
///
/// Scenario: an opening is made at noon from the bytes 0 to 31. The characters and the digest that the test writes were worked out apart from the code of the program.
///
/// Expected behavior:
/// - its code is the 43 characters of the bytes, and the code's digest is their sha256, `ea866a75…afffd0`;
/// - it is of `acme`, and ends 60 seconds after noon, which is how long an opening lasts;
/// - the code's `Debug` is `OpeningCode(…)`, and the opening's does not hold the characters.
#[test]
fn an_opening_ends_after_a_minute_and_its_code_is_not_written_by_debug() {
    let (opening, code) = made();

    assert_eq!(code.written(), COUNTED);
    assert_eq!(
        hexadecimal(code.digest().bytes()),
        "ea866a757e4c38babfa8127cbe9a409d3e1f93a00ff1488ff735fcf917afffd0"
    );
    assert_eq!(opening.organisation(), &organisation("acme"));
    assert_eq!(opening.ends(), after(60));
    assert_eq!(Opening::LASTS, 60);
    assert_eq!(format!("{code:?}"), "OpeningCode(…)");
    assert!(!format!("{opening:?}").contains(COUNTED));
}

/// An opening's code reads back from its own text, and a text of any other form is read as none, as half of one is.
///
/// Scenario: the characters of the bytes 0 to 31 are read as a code; then the same with one character fewer, with one more, and with one outside the URL-safe alphabet.
///
/// Expected behavior:
/// - the code is written as it was read;
/// - each of the other three is `NotDrawn`.
#[test]
fn an_openings_code_reads_back_from_its_own_form_alone() {
    let short = COUNTED.get(1..).unwrap();

    assert_eq!(OpeningCode::read(COUNTED).unwrap().written(), COUNTED);
    for text in [short.to_owned(), format!("{COUNTED}A"), format!("{short}+")] {
        assert_eq!(OpeningCode::read(&text), Err(NotDrawn), "{text}");
    }
}

/// An opening signs its own member in, by its own code, within its minute, once; and is refused for the first thing that is wrong, so that whoever has the code is told that it was used however late they come, and whoever has another learns nothing of it.
///
/// Scenario: the opening made at noon is taken by its code at once, and 59 seconds after; then 60 seconds after; then where it was used before, 30 and 60 seconds after; and then by another code, unused and used, within the minute and after it.
///
/// Expected behavior:
/// - the first two sign in the member numbered 2, of whom nothing else is to be kept;
/// - the third is refused as `Ended`, the two after it as `Used`, and each by another code as `Code`.
#[test]
fn an_opening_signs_its_member_in_or_is_refused_for_the_first_thing_that_is_wrong() {
    let (opening, own) = made();
    let another = OpeningCode::read(NINES).unwrap();
    let taken = |used, code, seconds| {
        let admitted = opening.taken(used, code, after(seconds))?;
        Ok((admitted.member(), admitted.first().cloned()))
    };

    for seconds in [0, 59] {
        let signed_in = taken(Use::Unused, &own, seconds);
        assert_eq!(signed_in, Ok((actor(2), None)), "{seconds}");
    }
    for (used, code, seconds, why) in [
        (Use::Unused, &own, 60, NotOpened::Ended),
        (Use::Used, &own, 30, NotOpened::Used),
        (Use::Used, &own, 60, NotOpened::Used),
        (Use::Unused, &another, 30, NotOpened::Code),
        (Use::Used, &another, 60, NotOpened::Code),
    ] {
        assert_eq!(taken(used, code, seconds), Err(why), "{used:?} {seconds}");
    }
}
