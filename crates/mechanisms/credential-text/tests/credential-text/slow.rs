// SPDX-License-Identifier: Apache-2.0
//! The texts that are written to make the reading slow: a reading that looks at one run of letters again at each opening in it does not end within the runner's limit for a test.

use firstorder_credential_text::found;

use crate::planted::{made_up, web_token};

/// How long each text of these tests is at the least, in bytes: as long as the longest body of a command.
const LONG: usize = 256 * 1024;

/// Returns `part`, over and over, as often as makes it `length` bytes at the least.
fn over_and_over(part: &str, length: usize) -> String {
    part.repeat(length.div_ceil(part.len()))
}

/// A text of many openings, each of which is followed by a run of letters that holds the next ones, is read in one pass.
///
/// Scenario: ten texts of 256 KiB: what a web token opens with, over and over; the same, in two halves and a third part, which is a letter too short for a signature; what the long form of a token that GitHub lends an app opens with, up to its web token's own opening, over and over; and the openings of a short token of GitHub's, of a key of Anthropic's and of a private key, each over and over, and the last once more, before a body of 63 letters each time; the opening of a private key once, before marks alone, and once before hyphens alone; and a row of digits, `m` and the opening of a key of Anthropic's, over and over, as after a colour that no terminal's code begins.
///
/// Expected behavior:
/// - none holds a credential, and each is read within the runner's limit.
#[test]
fn a_text_of_many_openings_is_read_in_one_pass() {
    let object = ["ey", "J"].concat();
    let half = over_and_over(&object, LONG / 2);
    let private = ["-----BEGIN ", "PRIVATE KEY-----"].concat();
    let hyphens = private.clone() + &"-".repeat(LONG);
    let marks = private.clone() + &over_and_over("\n> ", LONG);

    for (case, text) in [
        ("web tokens", over_and_over(&object, LONG)),
        ("in three parts", format!("{half}.{half}.{}", made_up(42))),
        (
            "lent",
            over_and_over(&["gh", "s_1_", &object].concat(), LONG),
        ),
        ("short", over_and_over(&["gh", "p_"].concat(), LONG)),
        ("a model's", over_and_over("sk-ant-a-", LONG)),
        ("armoured", over_and_over(&private, LONG)),
        (
            "armoured, with a body",
            over_and_over(&(private + &made_up(63)), LONG),
        ),
        ("armoured, before marks", marks),
        ("armoured, before hyphens", hyphens),
        (
            "coloured",
            over_and_over(&("1".repeat(1024) + "msk-ant-a-"), LONG),
        ),
    ] {
        assert!(text.len() >= LONG, "{case}");
        assert_eq!(found(&text), [], "{case}");
    }
}

/// A text of many credentials is read in one pass, and each is found.
///
/// Scenario: a signed web token and a space, over and over, 256 KiB of them; and a key of `OpenAI`'s whose body is 256 KiB long.
///
/// Expected behavior:
/// - as many are found as were written, the last at the text's last characters but one;
/// - the long key is one find, to its last character.
#[test]
fn a_text_of_many_credentials_is_read_in_one_pass() {
    let one = web_token(43) + " ";
    let times = LONG.div_ceil(one.len());
    let long = ["sk-", "proj-7"].concat() + &made_up(LONG);

    let many = found(&one.repeat(times));
    let key = found(&long);

    assert_eq!(many.len(), times);
    assert_eq!(many.last().map(|last| last.to), Some(times * one.len() - 1));
    let places: Vec<_> = key.iter().map(|key| (key.from, key.to)).collect();
    assert_eq!(places, [(1, long.len())]);
}
