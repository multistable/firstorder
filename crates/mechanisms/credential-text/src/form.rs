// SPDX-License-Identifier: Apache-2.0
//! The forms (of a credential), a closed list: how each is named, and how a sentence says it.

/// A form (of a credential): how the credentials of one maker or of one standard are written, by which a text that holds one is known. Where a maker publishes the form, it is the maker's; where none is published, it is that of the maker's credentials as scanners for secrets know them. Every form asks for at least eight different letters: a maker's, in what follows the opening; the id of an access key, in the whole of it, its opening among them; the older key of a user, on each side of its middle; a private key, in the one line that tells it; and a web token, in its signature. With fewer it is a stand-in, as a row of `x` is, and no credential. A form says nothing of whether a credential still opens anything.
///
/// Of some forms, none of the letters that it names may stand right before the credential, which would then be a part of a longer word. One that ends an escape is none of them: a character as an address writes it, `%` and two hexadecimal digits; one as JSON does, `\u` and four, or `\n`, `\r` or `\t`; or the code by which a terminal changes its colour, `ESC[`, digits and `;`, and `m`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// GitHub's tokens: `ghp_`, `gho_`, `ghu_`, `ghs_` or `ghr_`, and then at least 36 letters and digits.
    GithubToken,
    /// The token that GitHub lends an app, in its long form: `ghs_`, a number, `_`, and a signed JSON web token.
    GithubAppToken,
    /// GitHub's fine-grained personal tokens: `github_pat_`, and then at least 82 letters, digits and `_`.
    GithubFineGrainedToken,
    /// The id of an access key of AWS's: `AKIA`, or `ASIA` for a temporary one, and 16 capitals and digits, with no capital and no digit right before them, but one that ends an escape, and none right after. One that ends in `EXAMPLE`, as those of AWS's own documentation do, is none.
    AwsAccessKeyId,
    /// Anthropic's keys: `sk-ant-`, a word that names the key's use, perhaps with a number, `-`, and at least 40 letters, digits, `_` and `-`, a digit among the first 96 of them; with no letter and no digit right before it, but one that ends an escape.
    AnthropicKey,
    /// `OpenAI`'s keys of a project, of a service account or of an admin: `sk-proj-`, `sk-svcacct-` or `sk-admin-`, and at least 40 letters, digits, `_` and `-`, a digit among the first 96 of them; and its older key of a user: `sk-`, 20 letters and digits, `T3BlbkFJ`, and at least 20 more. Each with no letter and no digit right before it, but one that ends an escape.
    OpenaiKey,
    /// A private key, armoured as PEM (RFC 7468): the line that opens it, and after it, before the next `-----`, a run of at least 64 characters of base64, which is one whole line of it. It ends with the line that closes it, where one follows, and else with its last whole line. What stands between its lines is not looked at: so a text that quotes the line that opens one, and holds such a run after it that is something else, as a SHA-256 is, is taken for one; and one whose lines were broken again at fewer than 64 is not.
    PrivateKey,
    /// A signed JSON web token (RFC 7519): a header and a claims set, each a JSON object in the URL-safe alphabet, and a signature of at least 43 characters, which is 32 bytes, joined by `.`.
    SignedWebToken,
}

impl Form {
    /// Every form, in the order of the cases.
    pub const ALL: [Self; 8] = [
        Self::GithubToken,
        Self::GithubAppToken,
        Self::GithubFineGrainedToken,
        Self::AwsAccessKeyId,
        Self::AnthropicKey,
        Self::OpenaiKey,
        Self::PrivateKey,
        Self::SignedWebToken,
    ];

    /// Returns the form's name, for a program to branch on: lower-case letters and `-`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::GithubToken => "github-token",
            Self::GithubAppToken => "github-app-token",
            Self::GithubFineGrainedToken => "github-fine-grained-token",
            Self::AwsAccessKeyId => "aws-access-key-id",
            Self::AnthropicKey => "anthropic-key",
            Self::OpenaiKey => "openai-key",
            Self::PrivateKey => "private-key",
            Self::SignedWebToken => "jwt",
        }
    }

    /// Returns what a credential of the form is, for a sentence, with its article.
    #[must_use]
    pub const fn said(self) -> &'static str {
        match self {
            Self::GithubToken => "a token of GitHub's",
            Self::GithubAppToken => "a token that GitHub lends an app",
            Self::GithubFineGrainedToken => "a fine-grained token of GitHub's",
            Self::AwsAccessKeyId => "the id of an access key of AWS's",
            Self::AnthropicKey => "a key of Anthropic's",
            Self::OpenaiKey => "a key of OpenAI's",
            Self::PrivateKey => "a private key",
            Self::SignedWebToken => "a signed JSON web token",
        }
    }
}
