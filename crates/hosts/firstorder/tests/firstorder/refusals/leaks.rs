// SPDX-License-Identifier: Apache-2.0
//! The two lists of credentials, held to each other where both are seen: the forms for which a command is refused, and the rules by which a session's transcript is redacted. Each credential is made up, and put together while the test runs, so that no file holds one that a scan for secrets would take for real.

use access_domain::{Token, TokenType};
use board_application::leaks;
use credential_text::Form;
use sessions::Rules;

use crate::calls::CARD;
use crate::calls::attempts::{FAR, signed};
use crate::serve::LOCAL;

/// Returns `count` characters: a digit, and then letters of `MadeUpForATest`, over and over.
fn made_up(count: usize) -> String {
    let letters = "MadeUpForATest".chars().cycle();
    ['7'].into_iter().chain(letters).take(count).collect()
}

/// Returns a made-up web token, of the lengths that a signed one has.
fn web_token() -> String {
    let object = ["ey", "J"].concat();
    let [header, claims, signature] = [33, 60, 43].map(made_up);
    format!("{object}{header}.{object}{claims}.{signature}")
}

/// Returns a made-up credential of `form`, of a length that a true one has, and what the rules write in its place. Each form has its own here, so that one that is added to the list owes one.
fn specimen(form: Form) -> (String, &'static str) {
    let armour = |edge: &str| format!("-----{edge} PRIVATE KEY-----");
    match form {
        Form::GithubToken => (
            ["gh", "p_"].concat() + &made_up(36),
            "[redacted:github-token]",
        ),
        Form::GithubAppToken => (
            ["gh", "s_12345_"].concat() + &web_token(),
            "ghs_12345_[redacted:jwt]",
        ),
        Form::GithubFineGrainedToken => (
            ["github", "_pat_"].concat() + &made_up(82),
            "[redacted:github-fine-grained-token]",
        ),
        Form::AwsAccessKeyId => (
            ["AK", "IA"].concat() + &made_up(16).to_uppercase(),
            "[redacted:aws-access-key-id]",
        ),
        Form::AnthropicKey => (
            ["sk-ant-", "api03-"].concat() + &made_up(95),
            "[redacted:anthropic-key]",
        ),
        Form::OpenaiKey => (
            ["sk-", "proj-"].concat() + &made_up(156),
            "[redacted:openai-key]",
        ),
        Form::PrivateKey => (
            format!("{}\n{}\n{}", armour("BEGIN"), made_up(64), armour("END")),
            "[redacted:private-key]",
        ),
        Form::SignedWebToken => (web_token(), "[redacted:jwt]"),
    }
}

/// Whatever a command is refused for is blanked in a transcript too: a whole credential of each form, the program's own two among them, leaves none of the characters that are its secret.
///
/// Scenario: a made-up credential of each form of the list, the older key of a user of `OpenAI`'s, whose form has another opening, and the program's own two, made as access and a claim make them, each stand between two words: the text is asked whether it leaks, and is redacted by the rules that the binary carries.
///
/// Expected behavior:
/// - each leaks;
/// - each is redacted to its rule's name between the two words, but a token that GitHub lends an app: of that, the number of the app stands before the name of the rule of web tokens, which no part of its secret is in.
#[test]
fn what_a_command_is_refused_for_is_blanked_in_a_transcript_too() {
    let organisation = LOCAL.parse().unwrap();
    let kept = Token::made(TokenType::Pool, &organisation, &[0xa7; 32]);
    let older = ["sk-", &made_up(20), "T3Blbk", "FJ", &made_up(20)].concat();
    let others = [
        (older, "[redacted:openai-key]"),
        (kept.written().to_owned(), "[redacted:firstorder-token]"),
        (signed(LOCAL, CARD, FAR), "[redacted:firstorder-token]"),
    ];
    let rules = Rules::binary();

    for (credential, blanked) in Form::ALL.map(specimen).into_iter().chain(others) {
        let text = format!("before {credential} after");
        let redacted = rules.redact(&text);

        assert!(leaks(&text), "{blanked}");
        // Said by the rule alone, since what is left of a credential would be said whole.
        assert!(redacted == format!("before {blanked} after"), "{blanked}");
    }
}
