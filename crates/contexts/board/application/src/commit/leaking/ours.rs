// SPDX-License-Identifier: Apache-2.0
//! The program's own tokens in a text: one that access keeps, which its checksum makes certain, and an attempt's, which has no checksum and which no store keeps, so that its form alone tells it.

use access_application::Token;
use wire::access::{KeyId, OrganisationId};

use super::Held;

/// What every token of the program's begins with.
const OPENING: &str = "fo_";

/// The type of an attempt's token, as its text writes it.
const ATTEMPT: &str = "attempt";

/// How many characters stand after the organisation of a token that access keeps: 43 drawn at random, and 6 of its checksum.
const KEPT: usize = 49;

/// How many characters the name of the key that signs an attempt's token has.
const KEY: usize = 43;

/// How many characters an attempt's token's signature has: those of 64 bytes.
const SIGNATURE: usize = 86;

/// Returns each of the program's own tokens that `text` holds, in the order of their places.
pub(super) fn held(text: &str) -> Vec<Held> {
    let mut tokens = Vec::new();
    // Up to which byte the characters are counted, and how many they are.
    let (mut counted, mut before) = (0, 0);
    for (at, _) in text.match_indices(OPENING) {
        if at < counted {
            continue;
        }
        let Some((form, said, length)) = text.get(at..).and_then(token) else {
            continue;
        };
        before += text.get(counted..at).unwrap_or_default().chars().count();
        // A token is written in ASCII alone, so its bytes are its characters.
        tokens.push(Held {
            form,
            said: said.to_owned(),
            from: before + 1,
            to: before + length,
        });
        before += length;
        counted = at + length;
    }
    tokens
}

/// Returns the form of the token that `text` begins with, what a text that holds one is said to do, and how long it is; none where it begins with none, as where a token is cut short, or its checksum is not that of what precedes it.
fn token(text: &str) -> Option<(&'static str, &'static str, usize)> {
    let (r#type, after) = text.strip_prefix(OPENING)?.split_once('_')?;
    let (organisation, after) = after.split_once('_')?;
    if r#type != ATTEMPT {
        let length = text.len() - after.len() + KEPT;
        Token::read(text.get(..length)?).ok()?;
        return Some((
            "firstorder-token",
            "holds a token of this program's",
            length,
        ));
    }
    let (key, after) = after.split_at_checked(KEY)?;
    let (body, after) = after.strip_prefix('.')?.split_once('.')?;
    let signature = after.get(..SIGNATURE)?;
    let named = organisation.parse::<OrganisationId>().is_ok() && KeyId::read(key).is_some();
    // A body is a JSON object, whose first name follows its brace.
    let signed = body.starts_with("eyJ") && url_safe(body) && url_safe(signature);
    (named && signed).then_some((
        "firstorder-attempt-token",
        "reads as holding the token of an attempt, which is this program's own",
        text.len() - after.len() + SIGNATURE,
    ))
}

/// Returns whether every character of `text` is of the URL-safe alphabet of base64.
fn url_safe(text: &str) -> bool {
    text.bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
}
