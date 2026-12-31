// SPDX-License-Identifier: Apache-2.0
//! The reading of one text: whether a credential begins at a place of it, of which form, and how long it is.
//!
//! No text makes the reading slow. A place that opens a key costs at most [`LOOKED`] looks, since the whole of a key's body is measured only once it is one, and the search then goes on after its end. A web token's parts have no such bound, and so its first part is read once for each run of letters, however many openings the run holds.

use crate::Form;

/// How many letters of a key's body are looked at, at the most, to tell a key from a stand-in. It is no less than the least that any form asks for, and so many that hardly a true key has no digit among them.
const LOOKED: usize = 96;

/// How many different letters the body of a key, and the id of one, holds at the least: one with fewer is a stand-in, as a row of `x` is.
const DIFFERENT: u32 = 8;

/// The openings of GitHub's tokens.
const GITHUB: [&[u8]; 5] = [b"ghp_", b"gho_", b"ghu_", b"ghs_", b"ghr_"];

/// The openings of `OpenAI`'s keys.
const OPENAI: [&[u8]; 3] = [b"sk-proj-", b"sk-svcacct-", b"sk-admin-"];

/// How many characters the id of an access key of AWS's has.
const AWS_ID: usize = 20;

/// What a JSON object begins with in base64, where its first name follows its brace.
const OBJECT: &[u8] = b"eyJ";

/// How many letters a web token's header has at the least, and its claims: no JSON object that says anything is shorter.
const PART: usize = 11;

/// How many letters a web token's signature has at the least: those of 32 bytes.
const SIGNATURE: usize = 43;

/// How many letters of base64 follow the line that opens a private key at the least: one line of them.
const ARMOURED: usize = 64;

/// A text as it is read, from its first byte to its last.
pub(crate) struct Reading<'a> {
    /// The text.
    text: &'a [u8],
    /// Where the last run of letters ends that was read as the header of a web token. An opening before it stands in that run, and what follows the run is no other for it, so that it begins no token where the first in the run began none.
    header_read_to: usize,
}

impl<'a> Reading<'a> {
    /// Returns the reading of `text`, of which nothing is read yet.
    pub(crate) const fn of(text: &'a str) -> Self {
        Self {
            text: text.as_bytes(),
            header_read_to: 0,
        }
    }

    /// Returns the form and the length of the credential that begins at the byte `at`; none where none does. It is asked of the places in their order.
    pub(crate) fn at(&mut self, at: usize) -> Option<(Form, usize)> {
        let (before, rest) = self.text.split_at_checked(at)?;
        match rest.first()? {
            b'g' => of(Form::GithubToken, github(rest))
                .or_else(|| of(Form::GithubFineGrainedToken, fine_grained(rest)))
                .or_else(|| of(Form::GithubAppToken, self.app_token(at))),
            b'A' => of(Form::AwsAccessKeyId, aws_id(before, rest)),
            b's' if begins_a_word(before) => of(Form::AnthropicKey, anthropic(rest))
                .or_else(|| of(Form::OpenaiKey, openai(rest))),
            b'-' => of(Form::PrivateKey, private_key(rest)),
            b'e' => of(Form::SignedWebToken, self.web_token(at)),
            _ => None,
        }
    }

    /// Returns the length of the token that GitHub lends an app that begins at the byte `at`, where it has the long form.
    fn app_token(&mut self, at: usize) -> Option<usize> {
        let opening = b"ghs_";
        let after = self.text.get(at..)?.strip_prefix(opening)?;
        let number = run(after, |letter| letter.is_ascii_digit());
        if number == 0 || after.get(number) != Some(&b'_') {
            return None;
        }
        let named = opening.len() + number + 1;
        self.web_token(at + named).map(|token| named + token)
    }

    /// Returns the length of the signed web token that begins at the byte `at`.
    fn web_token(&mut self, at: usize) -> Option<usize> {
        let rest = self.text.get(at..)?;
        if at < self.header_read_to || !rest.starts_with(OBJECT) {
            return None;
        }
        let header = run(rest, url_safe);
        self.header_read_to = at + header;
        let claims = rest.get(header..)?.strip_prefix(b".")?;
        let said = run(claims, url_safe);
        let signature = claims.get(said..)?.strip_prefix(b".")?;
        let signed = run(signature, url_safe);
        let whole =
            header >= PART && claims.starts_with(OBJECT) && said >= PART && signed >= SIGNATURE;
        whole.then_some(header + 1 + said + 1 + signed)
    }
}

/// Returns `form` beside `length`, that of the credential of it at a place, where there is one.
fn of(form: Form, length: Option<usize>) -> Option<(Form, usize)> {
    length.map(|length| (form, length))
}

/// Returns the length of the token of GitHub's that `rest` begins with, where it has the short form.
fn github(rest: &[u8]) -> Option<usize> {
    let letters = |letter: u8| letter.is_ascii_alphanumeric();
    opened(rest, &GITHUB, letters, 36, various)
}

/// Returns the length of the fine-grained token of GitHub's that `rest` begins with.
fn fine_grained(rest: &[u8]) -> Option<usize> {
    let letters = |letter: u8| letter.is_ascii_alphanumeric() || letter == b'_';
    opened(rest, &[b"github_pat_"], letters, 82, various)
}

/// Returns the length of the id of an access key of AWS's that `rest`, what follows `before`, begins with.
fn aws_id(before: &[u8], rest: &[u8]) -> Option<usize> {
    let letters = |letter: u8| letter.is_ascii_uppercase() || letter.is_ascii_digit();
    let id = rest.get(..AWS_ID)?;
    let opens = id.starts_with(b"AKIA") || id.starts_with(b"ASIA");
    let beside = [before.last(), rest.get(AWS_ID)];
    let alone = !beside.into_iter().flatten().any(|letter| letters(*letter));
    let whole = opens && alone && run(id, letters) == AWS_ID && various(id);
    (whole && !id.ends_with(b"EXAMPLE")).then_some(AWS_ID)
}

/// Returns the length of the key of Anthropic's that `rest` begins with.
fn anthropic(rest: &[u8]) -> Option<usize> {
    let after = rest.strip_prefix(b"sk-ant-")?;
    let (word, after) = after.split_at_checked(run(after, |letter| letter.is_ascii_lowercase()))?;
    let key = after.get(run(after, |letter| letter.is_ascii_digit())..)?;
    if word.is_empty() {
        return None;
    }
    let length = opened(key, &[b"-"], url_safe, 40, various_with_a_digit)?;
    Some(rest.len() - key.len() + length)
}

/// Returns the length of the key of `OpenAI`'s that `rest` begins with.
fn openai(rest: &[u8]) -> Option<usize> {
    opened(rest, &OPENAI, url_safe, 40, various_with_a_digit)
}

/// Returns the length of the private key that `rest` begins with, from the line that opens it to the last letter of its body; what closes it is not asked for.
fn private_key(rest: &[u8]) -> Option<usize> {
    let after = rest.strip_prefix(b"-----BEGIN ")?;
    let label =
        |letter: u8| letter.is_ascii_uppercase() || letter.is_ascii_digit() || letter == b' ';
    let (label, after) = after.split_at_checked(run(after, label))?;
    let body = after.strip_prefix(b"-----")?;
    if !label.ends_with(b"PRIVATE KEY") {
        return None;
    }
    // How many letters were read, where the reading stands, and where the last letter ends.
    let (mut letters, mut at, mut end) = (0, 0, 0);
    loop {
        match body.get(at..)? {
            [b'\n' | b'\r', after @ ..] => {
                at += 1 + run(after, |letter| matches!(letter, b' ' | b'\t'));
            }
            [b'\\', b'n' | b'r', ..] => at += 2,
            [letter, ..] if letter.is_ascii_alphanumeric() || b"+/=".contains(letter) => {
                at += 1;
                letters += 1;
                end = at;
            }
            [] | [_, ..] => break,
        }
    }
    (letters >= ARMOURED).then_some(rest.len() - body.len() + end)
}

/// Returns the length of the key that `rest` begins with: one of `openings`, and a body of at least `least` of `letters`, as many as follow, of which the first [`LOOKED`] are `true_ones`.
fn opened(
    rest: &[u8],
    openings: &[&[u8]],
    letters: impl Fn(u8) -> bool,
    least: usize,
    true_ones: fn(&[u8]) -> bool,
) -> Option<usize> {
    let body = openings
        .iter()
        .find_map(|opening| rest.strip_prefix(*opening))?;
    let looked = body.get(..LOOKED).unwrap_or(body);
    let looked = looked.get(..run(looked, &letters))?;
    let whole = looked.len() >= least && true_ones(looked);
    whole.then(|| rest.len() - body.len() + run(body, &letters))
}

/// Returns how many of the bytes that `rest` begins with are `letters`.
fn run(rest: &[u8], letters: impl Fn(u8) -> bool) -> usize {
    rest.iter().take_while(|letter| letters(**letter)).count()
}

/// Returns whether `letter` is one of the URL-safe alphabet of base64.
fn url_safe(letter: u8) -> bool {
    letter.is_ascii_alphanumeric() || matches!(letter, b'-' | b'_')
}

/// Returns whether `body` holds at least [`DIFFERENT`] different letters.
fn various(body: &[u8]) -> bool {
    // One bit for each character of ASCII, which holds every letter of a body.
    let seen = body
        .iter()
        .fold(0_u128, |seen, letter| seen | 1 << (letter & 0x7f));
    seen.count_ones() >= DIFFERENT
}

/// Returns whether `body` is as [`various`] says, and holds a digit: words joined by hyphens hold none, for the most part.
fn various_with_a_digit(body: &[u8]) -> bool {
    body.iter().any(u8::is_ascii_digit) && various(body)
}

/// Returns whether a word may begin after `before`: where no letter and no digit stands last in it, or where the last is that of a line break or a tab as JSON writes one, `\n`.
fn begins_a_word(before: &[u8]) -> bool {
    match before {
        [] | [.., b'\\', b'n' | b'r' | b't'] => true,
        [.., last] => !last.is_ascii_alphanumeric(),
    }
}
