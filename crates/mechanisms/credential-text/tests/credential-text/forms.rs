// SPDX-License-Identifier: Apache-2.0
//! Each form (of a credential) is found where it stands, by its characters, whichever of its openings it has, and one a letter short of it is not.

use firstorder_credential_text::{Form, Found, found};

use crate::planted::{made_up, numbered, planted, private_key};

/// A credential of each form is found, by its form and the places of its first character and its last, and a text a letter short of the form holds none.
///
/// Scenario: for each form, a made-up credential of the least length that the form takes stands after a letter of two bytes and a space, and before a space and a word; then one whose body is a letter shorter stands there.
///
/// Expected behavior:
/// - the whole one is the one find, from the third character on, as many characters long as the form's opening and least body are;
/// - the short one is no find.
#[test]
fn each_form_is_found_at_its_place_and_one_a_letter_short_is_not() {
    let in_words = |credential: String| found(&format!("\u{e9} {credential} after"));

    for (form, length) in [
        (Form::GithubToken, 40),
        (Form::GithubAppToken, 93),
        (Form::GithubFineGrainedToken, 93),
        (Form::AwsAccessKeyId, 20),
        (Form::AnthropicKey, 53),
        (Form::OpenaiKey, 48),
        (Form::PrivateKey, 92),
        (Form::SignedWebToken, 83),
    ] {
        let whole = Found {
            form,
            from: 3,
            to: length + 2,
        };
        assert_eq!(in_words(planted(form, 0)), [whole], "{form:?}");
        assert_eq!(in_words(planted(form, 1)), [], "{form:?}");
    }
}

/// Every form that the crate lists has a name and words of its own.
///
/// Scenario: the name and the words of each form of the crate's list are read, in its order.
///
/// Expected behavior:
/// - they are those written here, one of each for each form.
#[test]
fn each_form_has_a_name_and_words_of_its_own() {
    let said = Form::ALL.map(|form| (form.name(), form.said()));

    assert_eq!(
        said,
        [
            ("github-token", "a token of GitHub's"),
            ("github-app-token", "a token that GitHub lends an app"),
            (
                "github-fine-grained-token",
                "a fine-grained token of GitHub's"
            ),
            ("aws-access-key-id", "the id of an access key of AWS's"),
            ("anthropic-key", "a key of Anthropic's"),
            ("openai-key", "a key of OpenAI's"),
            ("private-key", "a private key"),
            ("jwt", "a signed JSON web token"),
        ]
    );
}

/// A form is found by each of its openings, and with a longer body than the least, to that body's end.
///
/// Scenario: GitHub's four other openings, AWS's for a temporary key, a key of Anthropic's of another use with no number, the two other openings of `OpenAI`'s keys, and four more sorts of a private key, each with the least body that its form takes; then a token of GitHub's of 50 letters, and a key of `OpenAI`'s of 160.
///
/// Expected behavior:
/// - each is one find of its form, from its first character to its last.
#[test]
fn a_form_is_found_by_each_of_its_openings_and_to_its_end() {
    let github = ["o_", "u_", "s_", "r_"].map(|kind| {
        let token = ["gh", kind].concat() + &made_up(36);
        (Form::GithubToken, token)
    });
    let openai = ["svcacct-", "admin-"].map(|kind| {
        let key = ["sk-", kind].concat() + &numbered(40);
        (Form::OpenaiKey, key)
    });
    let private = ["RSA ", "EC ", "OPENSSH ", "ENCRYPTED "]
        .map(|sort| (Form::PrivateKey, private_key(sort, "\n", 64)));
    let others = [
        (
            Form::AwsAccessKeyId,
            planted(Form::AwsAccessKeyId, 0).replacen("AK", "AS", 1),
        ),
        (
            Form::AnthropicKey,
            ["sk-ant-", "admin-"].concat() + &numbered(40),
        ),
        (Form::GithubToken, ["gh", "p_"].concat() + &made_up(50)),
        (Form::OpenaiKey, planted(Form::OpenaiKey, 0) + &made_up(120)),
    ];

    for (form, credential) in github
        .into_iter()
        .chain(openai)
        .chain(private)
        .chain(others)
    {
        let whole = Found {
            form,
            from: 1,
            to: credential.len(),
        };
        assert_eq!(found(&credential), [whole], "{credential:.12}");
    }
}

/// A private key is found however its lines are broken, and the find ends at the last letter of its body.
///
/// Scenario: the line that opens a private key and a body of 64 letters, with nothing between the two, with the line break of another system, with a line break and an indent, and with one that is written out, `\n`; then a body of two lines of 40 letters, each with its line break, and the line that closes the key.
///
/// Expected behavior:
/// - each is one find, from its first character to the body's last letter, 27 characters, those of what breaks the line and those of the body: 91, 93, 96, 93 and 109 characters long.
#[test]
fn a_private_key_is_found_however_its_lines_are_broken() {
    let closed = format!(
        "{}\n{}\n{}PRIVATE KEY-----\n",
        private_key("", "\n", 40),
        made_up(40),
        "-----END "
    );
    let written = [
        (private_key("", "", 64), 91),
        (private_key("", "\r\n", 64), 93),
        (private_key("", "\n    ", 64), 96),
        (private_key("", "\\n", 64), 93),
        (closed, 109),
    ];

    for (text, to) in written {
        let whole = Found {
            form: Form::PrivateKey,
            from: 1,
            to,
        };
        assert_eq!(found(&text), [whole], "of {to}");
    }
}

/// A text's credentials are found each, in the order of their places, though nothing parts them.
///
/// Scenario: a key of `OpenAI`'s in quotation marks, a word that ends in a letter of three bytes, and a token of GitHub's with an id of AWS's straight after a full stop; then two private keys, the second straight after the first's body; and a key of Anthropic's after a line break that is written out, `\n`.
///
/// Expected behavior:
/// - the first text's three are found, from the characters 2, 59 and 100 on, and so are the two private keys, from 1 and 93 on;
/// - the key of Anthropic's is found from the fourth character on.
#[test]
fn a_texts_credentials_are_each_found_in_their_order() {
    let place = |form, from, length| Found {
        form,
        from,
        to: from + length - 1,
    };
    let [openai, github, aws, anthropic] = [
        Form::OpenaiKey,
        Form::GithubToken,
        Form::AwsAccessKeyId,
        Form::AnthropicKey,
    ]
    .map(|form| planted(form, 0));
    let keys = private_key("", "\n", 64).repeat(2);

    let three = found(&format!("\"{openai}\" words\u{20ac} {github}.{aws}"));
    let two = found(&keys);
    let broken = found(&format!("k\\n{anthropic}"));

    assert_eq!(
        three,
        [
            place(Form::OpenaiKey, 2, 48),
            place(Form::GithubToken, 59, 40),
            place(Form::AwsAccessKeyId, 100, 20),
        ]
    );
    assert_eq!(
        two,
        [
            place(Form::PrivateKey, 1, 92),
            place(Form::PrivateKey, 93, 92),
        ]
    );
    assert_eq!(broken, [place(Form::AnthropicKey, 4, 53)]);
}
