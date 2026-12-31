// SPDX-License-Identifier: Apache-2.0
//! The forms (of a credential), a closed list: how each is named, and how a sentence says it.

/// A form (of a credential): how the credentials of one maker or of one standard are written, by which a text that holds one is known. Where a maker publishes the form, it is the maker's; where none is published, it is that of the maker's credentials as scanners for secrets know them. Of the forms of a maker, what follows the opening holds at least eight different letters: with fewer it is a stand-in, as a row of `x` is, and no credential. A form says nothing of whether a credential still opens anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// GitHub's tokens: `ghp_`, `gho_`, `ghu_`, `ghs_` or `ghr_`, and then at least 36 letters and digits.
    GithubToken,
    /// The token that GitHub lends an app, in its long form: `ghs_`, a number, `_`, and a signed JSON web token.
    GithubAppToken,
    /// GitHub's fine-grained personal tokens: `github_pat_`, and then at least 82 letters, digits and `_`.
    GithubFineGrainedToken,
    /// The id of an access key of AWS's: `AKIA`, or `ASIA` for a temporary one, and 16 capitals and digits, which stand in no longer run of them. One that ends in `EXAMPLE`, as those of AWS's own documentation do, is none.
    AwsAccessKeyId,
    /// Anthropic's keys: `sk-ant-`, a word that names the key's use, perhaps with a number, `-`, and at least 40 letters, digits, `_` and `-`, a digit among the first 96 of them.
    AnthropicKey,
    /// `OpenAI`'s keys of a project, of a service account or of an admin: `sk-proj-`, `sk-svcacct-` or `sk-admin-`, and at least 40 letters, digits, `_` and `-`, a digit among the first 96 of them.
    OpenaiKey,
    /// A private key, armoured as PEM (RFC 7468): the line that opens it, and at least 64 characters of base64 after it, over as many lines as they take.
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
