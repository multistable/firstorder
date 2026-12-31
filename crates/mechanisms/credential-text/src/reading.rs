// SPDX-License-Identifier: Apache-2.0
//! The reading of one text: whether a credential begins at a place of it, of which form, and how long it is.
//!
//! No text makes the reading slow. A place that opens a key costs at most [`LOOKED`] looks, and one at each digit of a terminal's colour before it, since the whole of a key's body is measured only once it is one, and the search then goes on after its end. A web token's parts have no such bound, and so its first part is read once for each run of letters, however many openings the run holds. Nor has the body of a private key, which is read to the next `-----` and no further, since the next opening of one begins there at the soonest.

use crate::Form;

/// How many letters of a key's body are looked at, at the most, to tell a key from a stand-in. It is no less than the least that any form asks for, and so many that hardly a true key has no digit among them.
const LOOKED: usize = 96;

/// How many different letters every form asks for at the least: with fewer the text is a stand-in, as a row of `x` is.
const DIFFERENT: u32 = 8;

/// The openings of GitHub's tokens.
const GITHUB: [&[u8]; 5] = [b"ghp_", b"gho_", b"ghu_", b"ghs_", b"ghr_"];

/// The openings of `OpenAI`'s keys that name what the key is of.
const OPENAI: [&[u8]; 3] = [b"sk-proj-", b"sk-svcacct-", b"sk-admin-"];

/// What stands in the middle of `OpenAI`'s older key of a user, whose opening, `sk-`, says little.
const OPENAI_MIDDLE: &[u8] = b"T3BlbkFJ";

/// How many letters and digits stand before that middle, and after it at the least.
const OPENAI_HALF: usize = 20;

/// How many characters the id of an access key of AWS's has.
const AWS_ID: usize = 20;

/// What a JSON object begins with in base64, where its first name follows its brace.
const OBJECT: &[u8] = b"eyJ";

/// How many letters a web token's header has at the least, and its claims: no JSON object that says anything is shorter.
const PART: usize = 11;

/// How many letters a web token's signature has at the least: those of 32 bytes.
const SIGNATURE: usize = 43;

/// How many letters a whole line of a private key's body has at the least.
const LINE: usize = 64;

/// What begins the line that opens a private key and the one that closes it, and ends each.
const EDGE: &[u8] = b"-----";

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
            b's' if begins_a_word(before, |letter| letter.is_ascii_alphanumeric()) => {
                of(Form::AnthropicKey, anthropic(rest))
                    .or_else(|| of(Form::OpenaiKey, openai(rest)))
            }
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
        let long = header >= PART && said >= PART && signed >= SIGNATURE;
        let whole = long && claims.starts_with(OBJECT) && various(signature.get(..signed)?);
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
    let goes_on = rest.get(AWS_ID).is_some_and(|after| letters(*after));
    let alone = begins_a_word(before, letters) && !goes_on;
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
    opened(rest, &OPENAI, url_safe, 40, various_with_a_digit).or_else(|| older_openai(rest))
}

/// Returns the length of the key of `OpenAI`'s that `rest` begins with, where it is of the older form, a user's. Its middle tells it, and holds eight different letters of its own, so the letters on each side of that are asked for as many.
fn older_openai(rest: &[u8]) -> Option<usize> {
    let letters = |letter: u8| letter.is_ascii_alphanumeric();
    let (first, after) = rest.strip_prefix(b"sk-")?.split_at_checked(OPENAI_HALF)?;
    let last = after.strip_prefix(OPENAI_MIDDLE)?;
    let length = run(last, letters);
    let whole = run(first, letters) == OPENAI_HALF && length >= OPENAI_HALF;
    let true_one = various(first) && various(last.get(..length)?);
    (whole && true_one).then_some(rest.len() - last.len() + length)
}

/// Returns the length of the private key that `rest` begins with, from the line that opens it to the end of the one that closes it, or, where none does, to the end of its last whole line.
///
/// What tells a key is the line that opens it and one whole line of its body before the next [`EDGE`]. What stands between its lines is not looked at: numbers, marks and words among them, none has to be understood.
fn private_key(rest: &[u8]) -> Option<usize> {
    let body = after_edged(rest, b"BEGIN ")?;
    let edge = body.windows(EDGE.len()).position(|edge| edge == EDGE);
    let (body, after) = body.split_at_checked(edge.unwrap_or(body.len()))?;
    let last = last_whole_line(body)?;
    // A diff that takes the key out writes one hyphen more before the line that closes it.
    let hyphens = run(after, |letter| letter == b'-');
    let left = hyphens
        .checked_sub(EDGE.len())
        .and_then(|more| after_edged(after.get(more..)?, b"END "));
    let unclosed = rest.len() - after.len() - body.len() + last;
    Some(left.map_or(unclosed, |left| rest.len() - left.len()))
}

/// Returns what follows the line that opens a private key, or that closes one, which `rest` begins with, as `word` says which of the two.
fn after_edged<'a>(rest: &'a [u8], word: &[u8]) -> Option<&'a [u8]> {
    let after = rest.strip_prefix(EDGE)?.strip_prefix(word)?;
    let label =
        |letter: u8| letter.is_ascii_uppercase() || letter.is_ascii_digit() || letter == b' ';
    let (label, after) = after.split_at_checked(run(after, label))?;
    let after = after.strip_prefix(EDGE)?;
    label.ends_with(b"PRIVATE KEY").then_some(after)
}

/// Returns where the last whole line of a private key ends in `body`: a run of at least [`LINE`] letters of base64 that is [`various`]; none where there is none.
fn last_whole_line(body: &[u8]) -> Option<usize> {
    let (mut at, mut last) = (0, None);
    for line in body.split(|letter| !base64(*letter)) {
        at += line.len();
        if line.len() >= LINE && various(line) {
            last = Some(at);
        }
        at += 1;
    }
    last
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

/// Returns whether `letter` is one of the alphabet of base64, or `=`, which fills its last letters up.
fn base64(letter: u8) -> bool {
    letter.is_ascii_alphanumeric() || matches!(letter, b'+' | b'/' | b'=')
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

/// Returns whether a word of `letters` may begin after `before`: where none of them stands last in it, or where the one that does ends an escape, and so is of no word.
fn begins_a_word(before: &[u8], letters: impl Fn(u8) -> bool) -> bool {
    !before.last().is_some_and(|last| letters(*last)) || ends_an_escape(before)
}

/// Returns whether `before` ends with an escape: a character as an address writes it, `%` and two hexadecimal digits; one as JSON does, `\u` and four, or `\n`, `\r` or `\t`; or the code by which a terminal changes its colour, `ESC[`, digits and `;`, and `m`.
fn ends_an_escape(before: &[u8]) -> bool {
    match before {
        [.., b'\\', b'n' | b'r' | b't'] => true,
        [.., b'%', one, two] => [one, two].into_iter().all(u8::is_ascii_hexdigit),
        [.., b'\\', b'u', one, two, three, four] => [one, two, three, four]
            .into_iter()
            .all(u8::is_ascii_hexdigit),
        [colour @ .., b'm'] => {
            let numbers = colour.iter().rev();
            let numbers = numbers.take_while(|letter| matches!(letter, b'0'..=b'9' | b';'));
            colour
                .get(..colour.len() - numbers.count())
                .is_some_and(|before| before.ends_with(b"\x1b["))
        }
        [] | [.., _] => false,
    }
}
