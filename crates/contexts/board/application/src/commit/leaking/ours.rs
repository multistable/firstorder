// SPDX-License-Identifier: Apache-2.0
//! The program's own tokens in a text: one that access keeps, which its checksum makes certain, and an attempt's, which has no checksum and which no store keeps, so that its form alone tells it.

use access_application::Token;
use wire::AttemptText;

use super::Held;

/// What every token of the program's begins with.
const OPENING: &str = "fo_";

/// How many characters stand after the organisation of a token that access keeps: 43 drawn at random, and 6 of its checksum.
const KEPT: usize = 49;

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
    if let Some((attempts, _, length)) = AttemptText::at_the_start(text) {
        return attempts.says.starts_with(b"{").then_some((
            "firstorder-attempt-token",
            "reads as holding the token of an attempt, which is this program's own",
            length,
        ));
    }
    let (_, after) = text.strip_prefix(OPENING)?.split_once('_')?;
    let (_, after) = after.split_once('_')?;
    let length = text.len() - after.len() + KEPT;
    Token::read(text.get(..length)?).ok()?;
    Some((
        "firstorder-token",
        "holds a token of this program's",
        length,
    ))
}
