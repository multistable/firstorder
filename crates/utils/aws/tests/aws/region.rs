// SPDX-License-Identifier: Apache-2.0
//! A region of AWS: what is read as one, and what is refused.

use firstorder_aws::{NoRegion, Region};

/// A region is lower-case letters, digits and `-`, and is written as it was read.
///
/// Scenario: regions of one, two and three parts, and one of a single character.
///
/// Expected behavior:
/// - each is read, and written back as the same text.
#[test]
fn a_region_is_read_as_it_is_written() {
    for text in ["eu-west-2", "us-east-1", "us-gov-west-1", "a"] {
        let region = Region::read(text).unwrap();
        assert_eq!(region.as_str(), text);
        assert_eq!(region.to_string(), text);
    }
}

/// A text is refused where it is empty or holds a character other than a lower-case letter, a digit or `-`, since a region is one part of what a signature is scoped to.
///
/// Scenario: the empty text, capitals, a space, `/`, `_`, `.`, and a letter outside ASCII.
///
/// Expected behavior:
/// - each is refused, with the sentence that says what a region is.
#[test]
fn a_text_that_is_not_one_part_of_a_scope_is_no_region() {
    for text in [
        "",
        "EU-WEST-2",
        "eu west 2",
        "eu/west-2",
        "eu_west_2",
        "eu.west",
        "\u{e9}u-west-2",
    ] {
        assert_eq!(Region::read(text), Err(NoRegion), "{text:?}");
    }
    assert_eq!(
        NoRegion.to_string(),
        "A region of AWS is lower-case letters, digits and `-`, as `eu-west-2`, and this text is none."
    );
}
