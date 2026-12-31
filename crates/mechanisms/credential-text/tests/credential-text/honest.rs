// SPDX-License-Identifier: Apache-2.0
//! The honest texts that come near a credential, and hold none: what people and agents write of keys, and the long runs of letters that work is full of.

use firstorder_credential_text::{Form, found};

use crate::planted::{capitals, closing, made_up, planted, private_key, web_token};

/// A credential that is written as its beginning and `…`, and a stand-in in its place, are no finds.
///
/// Scenario: the opening of each form before `…`; the openings of the keys of GitHub, Anthropic and `OpenAI` before a row of 82 `x` and a digit, and that of `OpenAI`'s older key before a row of 20 on each side of its middle; the line that opens a private key, a row of 64 `x` and the line that closes it; a web token, and one that GitHub lends an app, whose parts are each a row after its opening; a key's opening before words that say where the key goes; the two ids that AWS's own documentation writes; and the line that opens a private key in the middle of a sentence, whose words are longer than a key's line.
///
/// Expected behavior:
/// - none holds a credential.
#[test]
fn a_beginning_and_a_stand_in_are_no_finds() {
    let openings = [
        "ghp_",
        "ghs_12345_eyJ",
        "github_pat_",
        "AKIA",
        "sk-ant-api03-",
        "sk-proj-",
        "eyJ",
    ];
    let rows = ["ghp_", "github_pat_", "sk-ant-api03-", "sk-proj-"];
    let sentence = "opens it, and what follows is the key itself in base64, line after line";
    let mut honest = openings
        .map(|opening| format!("{opening}\u{2026}"))
        .to_vec();
    honest.extend(rows.map(|opening| format!("{opening}{}7", "x".repeat(82))));
    let row = |count: usize| "x".repeat(count);
    let object = ["ey", "J"].concat();
    let token = format!("{object}{0}.{object}{0}.{1}", row(20), row(43));
    honest.push(["sk-", &row(20), "T3Blbk", "FJ", &row(20)].concat());
    honest.push(format!(
        "{}\n{}\n{}",
        private_key("", "", 0),
        row(64),
        closing()
    ));
    honest.push(format!("ghs_12345_{token}"));
    honest.push(token);
    honest.extend(["IOSFODNN7", "I44QH8DHB"].map(|id| ["AKIA", id, "EXAMPLE"].concat()));
    honest.push("sk-ant-api03-your-key-goes-here".to_owned());
    honest.push(format!("{} {sentence}", private_key("", "", 0)));

    for text in honest {
        assert_eq!(found(&text), [], "{text:.14}, of {}", text.len());
    }
}

/// A sentence that quotes the line that opens a private key is no find where nothing in it is as long as a whole line of one.
///
/// Scenario: two sentences of a guide, in each of which that line stands in quotation marks: before the ids of two commits, of 40 digits each, and before the path of a file, which is 52 letters and `/` long.
///
/// Expected behavior:
/// - neither holds a credential.
#[test]
fn a_sentence_that_quotes_the_line_that_opens_a_private_key_is_no_find() {
    let line = private_key("", "", 0);
    let [read, mended] = [
        "5933aba18c2f4d7e9b1a3c5d7f9e0b2d4f6a8c0e",
        "f3825ce171c40ef90f2b0ff4433fa221581d1d31",
    ];
    let file = "crates/contexts/board/application/src/commit/leaking.rs";

    let commits =
        format!("It opens with \"{line}\", is read since {read} and was mended in {mended}.");
    let path = format!("What opens with \"{line}\" is refused: see {file}.");

    assert_eq!(found(&commits), [], "two commits");
    assert_eq!(found(&path), [], "a path");
}

/// A private key whose lines were broken again at fewer than 64 letters is not found: this is what the rule lets pass, and no honest text.
///
/// Scenario: a private key of 192 letters whose lines have 48, and one of 80 whose lines have 40, each with the line that closes it.
///
/// Expected behavior:
/// - neither is found.
#[test]
fn a_private_key_whose_lines_were_broken_shorter_is_not_found() {
    for (letters, lines) in [(48, 4), (40, 2)] {
        let body = [made_up(letters), String::new()].join("\n").repeat(lines);
        let text = format!("{}\n{body}{}\n", private_key("", "", 0), closing());

        assert_eq!(found(&text), [], "lines of {letters}");
    }
}

/// The names, the digests and the encoded files of ordinary work are no finds, however long.
///
/// Scenario: a commit's id, a SHA-256 in hexadecimal and a SHA-512 in base64; every letter of base64, over and over, more than 10,000 of them, and those of its URL-safe alphabet; two names of branches, in which `sk-ant-` and `sk-admin-` each stand inside a word, before more than 40 characters with a digit among them; a certificate and a public key; the id of a user of AWS's; and an id of an access key of AWS's inside a longer run of capitals and digits, by a character before it and by one after it.
///
/// Expected behavior:
/// - none holds a credential.
#[test]
fn the_long_texts_of_ordinary_work_are_no_finds() {
    let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let encoded = |last: &str| [alphabet, last].concat().repeat(157);
    let armoured = |sort: &str| format!("-----BEGIN {sort}-----\n{}\n", made_up(64));
    let id = planted(Form::AwsAccessKeyId, 0);
    let honest = [
        "5933aba18c2f4d7e9b1a3c5d7f9e0b2d4f6a8c0e".to_owned(),
        "d5ca11080ff1032eed71c70221a4d0d44639b7b0ccc967c7b14c0e3ce039aee9".to_owned(),
        format!("{}==", made_up(86)),
        encoded("+/"),
        encoded("-_"),
        "task-ant-colony-optimisation-of-the-scheduler-for-the-year-2027".to_owned(),
        "desk-admin-pages-that-list-every-open-card-of-the-year-2027".to_owned(),
        armoured("CERTIFICATE"),
        armoured("PUBLIC KEY"),
        ["AI", "DA"].concat() + &capitals(16),
        format!("X{id}"),
        format!("{id}7"),
    ];

    for text in honest {
        assert_eq!(found(&text), [], "{text:.14}, of {}", text.len());
    }
}

/// A web token that is not signed, or that is but a part of one, is no find: whoever holds it holds nothing that opens anything.
///
/// Scenario: a web token with no signature, one whose signature is cut to 42 letters, a header alone, a header and a signature with no claims, and three parts of which the second is no JSON object.
///
/// Expected behavior:
/// - none holds a credential.
#[test]
fn a_web_token_that_is_not_signed_is_no_find() {
    let whole = web_token(43);
    let [header, claims, signature] = whole.split('.').collect::<Vec<_>>()[..] else {
        panic!("a web token has three parts");
    };

    for text in [
        format!("{header}.{claims}."),
        web_token(42),
        header.to_owned(),
        format!("{header}.{signature}"),
        format!("{header}.{signature}.{signature}"),
    ] {
        assert_eq!(found(&text), [], "{text:.14}, of {}", text.len());
    }
}
