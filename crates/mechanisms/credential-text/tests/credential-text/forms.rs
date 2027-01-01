// SPDX-License-Identifier: Apache-2.0
//! Each form (of a credential) is found where it stands, by its characters, whichever of its openings it has, and one a letter short of it is not.

use firstorder_credential_text::{Form, Found, found};

use crate::planted::{closing, made_up, numbered, older_openai, planted, private_key};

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
/// Scenario: GitHub's four other openings, AWS's for a temporary key, a key of Anthropic's of another use with no number, the two other openings of `OpenAI`'s keys and its older key of a user, and four more sorts of a private key, each with the least body that its form takes; then a token of GitHub's of 50 letters, and a key of `OpenAI`'s of 160.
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
        (Form::OpenaiKey, older_openai(20, 20)),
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

/// A private key with nothing to close it is found however its line is broken off from the line that opens it, and the find ends at the last letter of its last whole line.
///
/// Scenario: the line that opens a private key and a body of 64 letters, with nothing between the two, with the line break of another system, with a line break and an indent, and with one that is written out, `\n`.
///
/// Expected behavior:
/// - each is one find, from its first character to the body's last letter, 27 characters, those of what breaks the line and those of the body: 91, 93, 96 and 93 characters long.
#[test]
fn a_private_key_is_found_however_its_lines_are_broken() {
    let written = [
        (private_key("", "", 64), 91),
        (private_key("", "\r\n", 64), 93),
        (private_key("", "\n    ", 64), 96),
        (private_key("", "\\n", 64), 93),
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

/// A private key is found as a careless hand pastes it, whatever stands between its lines, and the find goes from the line that opens it to the end of the one that closes it, counted in characters.
///
/// Scenario: a private key whose body has two lines of 64 letters and a last one of 24, with the line that closes it: with a blank at the end of the line that opens it, with one at the end of each line, with its lines joined by a blank, as a shell prints a variable that is not quoted, in a quoted reply, in a diff that takes it out and in one that puts it in, after `//`, with its lines numbered from 12 on as `cat -n` numbers them, with its line breaks written out in each of the two ways, and as strings of code joined by `+`; in the older form, with the two headers of a passphrase, as it is and in a diff that adds it; and without the line that closes it. Then in a terminal's frame, each line after a character of three bytes and a blank, with a token of GitHub's on the line after it.
///
/// Expected behavior:
/// - each is one find, from its first `-` to the last of the line that closes it, but the diff that takes it out from its second, since the first is the diff's;
/// - with nothing to close it, it ends with its last whole line;
/// - in the frame, it and the token are each at the place of their characters.
#[test]
fn a_private_key_is_found_as_it_is_pasted() {
    let [whole, last] = [64, 24].map(made_up);
    let lines = |opening: String| {
        [
            opening,
            whole.clone(),
            whole.clone(),
            last.clone(),
            closing(),
        ]
    };
    let bare = lines(private_key("", "", 0));
    let marked = |mark: &str| bare.clone().map(|line| [mark, &line].concat()).join("\n");
    let numbered: Vec<_> = (12..)
        .zip(&bare)
        .map(|(n, line)| format!("{n:6}\t{line}"))
        .collect();
    let headers = format!(
        "\nProc-Type: 4,ENCRYPTED\nDEK-Info: AES-128-CBC,{}\n",
        "0A1B".repeat(8)
    );
    let older = lines(private_key("RSA ", "", 0) + &headers).join("\n");
    let blank = marked("").replacen('\n', " \n", 1);
    let strings = bare
        .clone()
        .map(|line| format!("\"{line}\\n\""))
        .join(" +\n");
    let form = Form::PrivateKey;

    for (case, text, from, to) in [
        ("a blank after the opening", blank, 1, 209),
        ("a blank after each line", bare.join(" \n"), 1, 212),
        ("joined", bare.join(" "), 1, 208),
        ("a reply", marked("> "), 3, 218),
        ("taken out", marked("-"), 2, 213),
        ("put in", marked("+"), 2, 213),
        ("a comment of code", marked("// "), 4, 223),
        ("numbered", numbered.join("\n"), 8, 243),
        ("written out", bare.join("\\n"), 1, 212),
        ("written out in two", bare.join("\\r\\n"), 1, 220),
        ("strings", strings, 2, 233),
        ("headers", older.clone(), 1, 291),
        (
            "headers put in",
            ["+", &older].concat().replace('\n', "\n+"),
            2,
            299,
        ),
        ("not closed", bare[..4].join("\n"), 1, 157),
    ] {
        assert_eq!(found(&text), [Found { form, from, to }], "{case}");
    }
    let framed = format!(
        "{}\n\u{2502} {}",
        marked("\u{2502} "),
        planted(Form::GithubToken, 0)
    );
    let places: Vec<_> = found(&framed)
        .iter()
        .map(|found| (found.form, found.from, found.to))
        .collect();
    assert_eq!(places, [(form, 3, 218), (Form::GithubToken, 222, 261)]);
}

/// A text that quotes the line that opens a private key is taken for one where it holds, after it, a run of 64 letters of base64 that is something else, since what stands between is not looked at.
///
/// Scenario: two sentences of a guide, in each of which that line stands in quotation marks: before the SHA-256 of a file, which has 64 digits, and before the paths of two files, the second of which is 66 letters and `/` long.
///
/// Expected behavior:
/// - each is one find, from the first `-` of the line that is quoted to the last letter of that run.
#[test]
fn a_sentence_that_quotes_the_opening_line_and_a_digest_is_taken_for_a_key() {
    let line = private_key("", "", 0);
    let digest = "d5ca11080ff1032eed71c70221a4d0d44639b7b0ccc967c7b14c0e3ce039aee9";
    let code = "crates/contexts/board/application";
    let form = Form::PrivateKey;

    let summed = format!("The file opens with \"{line}\"; its sha256 is {digest}.");
    let placed = format!(
        "What opens with \"{line}\" is refused: see {code}/src/commit/leaking.rs and {code}/tests/application/commit/leaking.rs."
    );

    assert_eq!(
        found(&summed),
        [Found {
            form,
            from: 22,
            to: 129
        }]
    );
    assert_eq!(
        found(&placed),
        [Found {
            form,
            from: 18,
            to: 188
        }]
    );
}

/// A key is found straight after an escape, whose last letter is no letter of a word; where the same letter ends no escape, the key is a part of a longer word, and no find.
///
/// Scenario: after each escape, a key of Anthropic's, one of `OpenAI`'s, its older one and the id of an access key of AWS's: after `%3D` and `%2f`, as an address writes a character; after `\u0022`, `\n`, `\r` and `\t`, as JSON does; and after two codes by which a terminal changes its colour. Then after the four of these that end so without their first character, and after `%3` and a letter that is no digit of 16.
///
/// Expected behavior:
/// - each is found from the first character after the escape;
/// - after what is no escape, no key of the two vendors is; and nor is the id, where a capital or a digit stands before it.
#[test]
fn a_key_is_found_straight_after_an_escape() {
    let keys = [
        (Form::AnthropicKey, planted(Form::AnthropicKey, 0)),
        (Form::OpenaiKey, planted(Form::OpenaiKey, 0)),
        (Form::OpenaiKey, older_openai(20, 20)),
        (Form::AwsAccessKeyId, planted(Form::AwsAccessKeyId, 0)),
    ];

    for escape in [
        "%3D",
        "%2f",
        "\\u0022",
        "\\n",
        "\\r",
        "\\t",
        "\u{1b}[32m",
        "\u{1b}[1;31m",
    ] {
        for (form, key) in &keys {
            let after = Found {
                form: *form,
                from: escape.len() + 1,
                to: escape.len() + key.len(),
            };
            let case = format!("{escape:?}, {form:?}");
            assert_eq!(found(&format!("{escape}{key}")), [after], "{case}");
        }
    }
    for (form, key) in &keys {
        let before: &[&str] = if *form == Form::AwsAccessKeyId {
            &["3D", "u0022", "%3G"]
        } else {
            &["3D", "u0022", "n", "[32m", "%3G"]
        };
        for word in before {
            let case = format!("{word:?}, {form:?}");
            assert_eq!(found(&format!("{word}{key}")), [], "{case}");
        }
    }
}

/// The older key of a user of `OpenAI`'s is found by its middle, with 20 letters and digits before that and 20 after it.
///
/// Scenario: such a key with 21 letters after its middle; then one with 19 before its middle, one with 21 there, one with 19 after it, and one whose middle has another last letter.
///
/// Expected behavior:
/// - the first is one find, to its last letter, and none of the others is a find.
#[test]
fn an_older_key_of_openais_is_found_by_its_middle() {
    let form = Form::OpenaiKey;
    let other = older_openai(20, 20).replacen("FJ", "FK", 1);

    let longer = found(&older_openai(20, 21));

    assert_eq!(
        longer,
        [Found {
            form,
            from: 1,
            to: 52
        }]
    );
    for near in [
        older_openai(19, 20),
        older_openai(21, 20),
        older_openai(20, 19),
        other,
    ] {
        assert_eq!(found(&near), [], "{near:.14}, of {}", near.len());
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
