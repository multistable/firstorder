// SPDX-License-Identifier: Apache-2.0
//! The rules (of redaction): patterns of credentials, each with its name, which blank what they match; and the one set that the binary carries.

use std::borrow::Cow;

use regex::Regex;
use serde_json::{Value, json};

use crate::Digest;

/// What a match becomes, with the rule's name in place of `<rule>`. The rules' digest covers it, since a change of it changes what a redaction writes.
const BECOMES: &str = "[redacted:<rule>]";

/// A rule (of redaction): a name and a pattern, in the syntax of the `regex` crate, that matches one form of credential.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    /// What a match says it was: lower-case letters, digits and `-`.
    name: &'static str,
    /// What it matches.
    pattern: &'static str,
}

impl Rule {
    /// Returns the rule named `name` that matches `pattern`.
    #[must_use]
    pub const fn new(name: &'static str, pattern: &'static str) -> Self {
        Self { name, pattern }
    }

    /// Returns its name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Returns its pattern.
    #[must_use]
    pub const fn pattern(&self) -> &'static str {
        self.pattern
    }
}

/// The rules (of redaction) of one set, each read once, in their order, with the set's digest.
#[derive(Clone, Debug)]
pub struct Rules {
    /// Each rule, with its pattern read and what its match becomes.
    read: Vec<(Rule, Regex, String)>,
    /// The digest of the set.
    digest: Digest,
}

/// A rule whose pattern the `regex` crate does not read, by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unreadable(pub &'static str);

impl Rules {
    /// How far back from a match's end, in bytes, its rule's search goes on: further than any rule's opening is long, and than the longest credential of a rule whose body is bounded, so that a credential that another of its own rule ran into is found again, while a text of many openings, one inside another, is searched again over a bounded length for each match.
    pub const REACH: usize = 256;

    /// The rules that the binary carries, each written from the form in which its maker publishes the credential, so that a match is that credential and seldom anything else. A credential that one of them knows is blanked whole wherever it lies, beside another with nothing between them or inside one ([`Rules::redact`]). What none of them finds: a credential that no rule knows, such as a cloud's secret key or a password, which has no form of its own; one cut short of the least that its rule asks for, as this program's own token is with fewer than the 43 characters of its secret; a credential cut across two lines, or across two strings of one line; one inside an address; and one that begins more than [`Rules::REACH`] bytes before the end of a match of its own rule, as a JSON web token written against a short one, with nothing between them, does where its `eyJ` and its header are longer than that: its claims and its signature are left.
    pub const BINARY: [Rule; 16] = [
        // This program's own token: `fo_`; two words, each followed by `_`, the first of lower-case letters, the second a lower-case letter and then 1 to 38 lower-case letters, digits or hyphens; and 49 characters of the URL-safe alphabet, the first 43 its secret and the last 6 a checksum. The rule takes the secret with as much of the checksum as follows it, so that a token cut short in its checksum, whose secret is whole, is blanked too. One cut short in its secret is left. A signed token has 43 characters in place of the 49, the name of its key, and goes on: `.`, a body, which is a JSON object, so `eyJ` in base64url, `.`, and a signature of 86 characters. The rule takes as much of the body and of the signature as follows.
        Rule::new(
            "firstorder-token",
            "fo_[a-z]+_[a-z][a-z0-9-]{1,38}_[A-Za-z0-9_-]{43,49}(?:\\.eyJ[A-Za-z0-9_-]*(?:\\.[A-Za-z0-9_-]{0,86})?)?",
        ),
        // GitHub's tokens: `ghp_`, `gho_`, `ghu_`, `ghs_` or `ghr_`, then at least 36 letters and digits, 255 characters in all at most.
        Rule::new("github-token", "gh[oprsu]_[A-Za-z0-9]{36,251}"),
        // GitHub's fine-grained personal tokens: `github_pat_`, then at least 82 letters, digits and `_`.
        Rule::new(
            "github-fine-grained-token",
            "github_pat_[A-Za-z0-9_]{82,244}",
        ),
        // An AWS access key's id: `AKIA`, or `ASIA` for a temporary one, then 16 capitals and digits.
        Rule::new("aws-access-key-id", "(?:AKIA|ASIA)[A-Z0-9]{16}"),
        // Anthropic's keys: `sk-ant-`, a word that names the key's use, perhaps with a number, `-`, and the key.
        Rule::new("anthropic-key", "sk-ant-[a-z]+[0-9]*-[A-Za-z0-9_-]{32,}"),
        // OpenAI's keys of a project, a service account or an admin: `sk-proj-`, `sk-svcacct-` or `sk-admin-`, and the key; and its older key of a user: `sk-`, 20 letters and digits, `T3BlbkFJ`, and at least 20 more.
        Rule::new(
            "openai-key",
            "sk-(?:(?:proj|svcacct|admin)-[A-Za-z0-9_-]{32,}|[A-Za-z0-9]{20}T3BlbkFJ[A-Za-z0-9]{20,})",
        ),
        // Slack's tokens: `xoxb-`, `xoxp-`, `xoxa-`, `xoxe-`, `xoxo-`, `xoxr-` or `xoxs-`, and an app's `xapp-`, then the token.
        Rule::new("slack-token", "(?:xox[abeoprs]|xapp)-[A-Za-z0-9-]{10,}"),
        // Slack's incoming webhooks and a workflow's triggers, whose address is the credential.
        Rule::new(
            "slack-webhook",
            "https://hooks\\.slack\\.com/(?:services|workflows|triggers)/[A-Za-z0-9_/-]{20,}",
        ),
        // Linear's personal API keys: `lin_api_`, and the key.
        Rule::new("linear-key", "lin_api_[A-Za-z0-9]{32,}"),
        // Sentry's tokens: `sntrys_` or `sntryu_`, and the token.
        Rule::new("sentry-token", "sntry[su]_[A-Za-z0-9+/=_]{32,}"),
        // Google's API keys: `AIza`, then 35 letters, digits, `-` and `_`.
        Rule::new("google-api-key", "AIza[A-Za-z0-9_-]{35}"),
        // Stripe's secret and restricted keys, live or of a test account: `sk_` or `rk_`, `live_` or `test_`, and the key.
        Rule::new("stripe-key", "[rs]k_(?:live|test)_[A-Za-z0-9]{24,}"),
        // npm's access tokens: `npm_`, then 36 letters and digits.
        Rule::new("npm-token", "npm_[A-Za-z0-9]{36}"),
        // PyPI's API tokens: `pypi-`, and the token.
        Rule::new("pypi-token", "pypi-[A-Za-z0-9_-]{50,}"),
        // A JSON web token: a header and a claims set, each a JSON object, so `eyJ` in base64url, and a signature, joined by `.`.
        Rule::new(
            "jwt",
            "eyJ[A-Za-z0-9_-]{8,}\\.eyJ[A-Za-z0-9_-]{8,}\\.[A-Za-z0-9_-]{16,}",
        ),
        // A private key, armoured as PEM: from its first line to its last, whatever lies between.
        Rule::new(
            "private-key",
            "(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
        ),
    ];

    /// Returns the set of `rules`, in their order.
    ///
    /// # Errors
    ///
    /// [`Unreadable`], with its name, for the first rule whose pattern is no pattern of the `regex` crate.
    pub fn of(rules: &[Rule]) -> Result<Self, Unreadable> {
        let read = rules.iter().map(|rule| {
            let regex = Regex::new(rule.pattern).map_err(|_| Unreadable(rule.name))?;
            Ok((*rule, regex, BECOMES.replace("<rule>", rule.name)))
        });
        let read = read.collect::<Result<Vec<_>, _>>()?;
        let named: Vec<Value> = rules
            .iter()
            .map(|rule| json!([rule.name, rule.pattern]))
            .collect();
        let text = json!({ "becomes": BECOMES, "rules": named }).to_string();
        Ok(Self {
            read,
            digest: Digest::of(text.as_bytes()),
        })
    }

    /// Returns the rules that the binary carries, [`Rules::BINARY`].
    #[must_use]
    #[expect(
        clippy::missing_panics_doc,
        reason = "the binary's patterns are constants, and a test reads each"
    )]
    pub fn binary() -> Self {
        #[expect(
            clippy::expect_used,
            reason = "the binary's patterns are constants, and a test reads each"
        )]
        Self::of(&Self::BINARY).expect("the binary's own rules are read")
    }

    /// Returns the set's digest: the SHA-256 of a JSON object that holds what a match becomes, as `becomes`, and each rule's name and pattern, in order, as `rules`. So any change to the set moves it, and two sets alike have one.
    #[must_use]
    pub const fn digest(&self) -> &Digest {
        &self.digest
    }

    /// Returns each rule of the set, in its order.
    pub fn rules(&self) -> impl Iterator<Item = Rule> + '_ {
        self.read.iter().map(|(rule, _, _)| *rule)
    }

    /// Returns `text` with what its rules match blanked. Every rule's matches are found in `text` as it was given, each rule's search going on after a match from the place after that match's first character or from [`Rules::REACH`] bytes before its end, whichever is later. Matches that overlap or touch are joined, and each joined span is replaced once by `[redacted:` and the name of the rule whose match begins first in it, the set's first where two begin together. So a match never hides a credential that another rule matches, nor one of its own rule that begins within its last [`Rules::REACH`] bytes; and redacting twice gives what redacting once gave. The text itself where nothing matches.
    #[must_use]
    pub fn redact<'a>(&self, text: &'a str) -> Cow<'a, str> {
        let mut matches: Vec<(usize, usize, &str)> = Vec::new();
        for (_, regex, becomes) in &self.read {
            let mut from = Some(0);
            while let Some(found) = from.and_then(|from| regex.find_at(text, from)) {
                matches.push((found.start(), found.end(), becomes));
                let back = boundary_from(text, found.end().saturating_sub(Self::REACH));
                from = after_first(text, found.start()).map(|after| after.max(back));
            }
        }
        if matches.is_empty() {
            return Cow::Borrowed(text);
        }
        // A stable sort keeps the set's order among matches that begin together.
        matches.sort_by_key(|(start, _, _)| *start);
        let mut redacted = String::with_capacity(text.len());
        let mut written = 0;
        let mut matches = matches.into_iter().peekable();
        while let Some((start, mut end, becomes)) = matches.next() {
            while let Some((_, later, _)) = matches.next_if(|(next, _, _)| *next <= end) {
                end = end.max(later);
            }
            redacted.push_str(text.get(written..start).unwrap_or_default());
            redacted.push_str(becomes);
            written = end;
        }
        redacted.push_str(text.get(written..).unwrap_or_default());
        Cow::Owned(redacted)
    }
}

/// Returns the place of the character after the one at `place` in `text`; none at its end.
fn after_first(text: &str, place: usize) -> Option<usize> {
    let character = text.get(place..)?.chars().next()?;
    Some(place + character.len_utf8())
}

/// Returns the first place at or after `place` where a character of `text` begins.
fn boundary_from(text: &str, place: usize) -> usize {
    (place..text.len())
        .find(|at| text.is_char_boundary(*at))
        .unwrap_or(text.len())
}
