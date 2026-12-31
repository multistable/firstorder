// SPDX-License-Identifier: Apache-2.0
//! Credentials made up for the tests: each is put together from parts while a test runs, of the letters `MadeUpForATest`, so that no file holds one that a scan for secrets would take for real; and no test's failure says one whole, for what is kept of a run.

use firstorder_credential_text::Form;

/// Returns `count` letters of `MadeUpForATest`, over and over.
pub(crate) fn made_up(count: usize) -> String {
    "MadeUpForATest".chars().cycle().take(count).collect()
}

/// Returns `count` characters, all letters of `MadeUpForATest` but the last, which is a digit.
pub(crate) fn numbered(count: usize) -> String {
    made_up(count - 1) + "7"
}

/// Returns `count` capitals of `MADEUPFORATEST`, over and over.
pub(crate) fn capitals(count: usize) -> String {
    made_up(count).to_uppercase()
}

/// Returns a web token whose header has 15 letters, whose claims have 23, and whose signature has `signature`.
pub(crate) fn web_token(signature: usize) -> String {
    let object = ["ey", "J"].concat();
    let parts = [made_up(12), made_up(20), made_up(signature)];
    let [header, claims, signature] = parts;
    format!("{object}{header}.{object}{claims}.{signature}")
}

/// Returns what opens a private key of the sort `sort`, a word and a space or nothing, with a line break as `breaks` writes it and a body of `body` letters.
pub(crate) fn private_key(sort: &str, breaks: &str, body: usize) -> String {
    let opening = ["-----BEGIN ", sort, "PRIVATE KEY-----"].concat();
    format!("{opening}{breaks}{}", made_up(body))
}

/// Returns the line that closes a private key of no sort.
pub(crate) fn closing() -> String {
    ["-----END ", "PRIVATE KEY-----"].concat()
}

/// Returns the older key of a user of `OpenAI`'s, with `before` letters before its middle and `after` letters after it.
pub(crate) fn older_openai(before: usize, after: usize) -> String {
    ["sk-", &made_up(before), "T3Blbk", "FJ", &made_up(after)].concat()
}

/// Returns a made-up credential of `form`, whose body is `short` letters shorter than the least that the form asks for.
pub(crate) fn planted(form: Form, short: usize) -> String {
    match form {
        Form::GithubToken => ["gh", "p_"].concat() + &made_up(36 - short),
        Form::GithubAppToken => ["gh", "s_12345_"].concat() + &web_token(43 - short),
        Form::GithubFineGrainedToken => ["github", "_pat_"].concat() + &made_up(82 - short),
        Form::AwsAccessKeyId => ["AK", "IA"].concat() + &capitals(16 - short),
        Form::AnthropicKey => ["sk-ant-", "api03-"].concat() + &numbered(40 - short),
        Form::OpenaiKey => ["sk-", "proj-"].concat() + &numbered(40 - short),
        Form::PrivateKey => private_key("", "\n", 64 - short),
        Form::SignedWebToken => web_token(43 - short),
    }
}
