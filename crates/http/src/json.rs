// SPDX-License-Identifier: Apache-2.0
//! The one reader of a body of JSON, and the one sentence for each way in which a body is not what its endpoint takes: that it is no JSON, and that it is JSON of another shape. Neither says back a text that stands where the endpoint takes none.

use serde::de::DeserializeOwned;
use wire::Code;

use crate::answer::{Asked, Stop};

/// Whether whoever sent a body is told what its reader says of it, where it does not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// They are told where it stops being JSON, or what of it is not what the endpoint takes.
    Told,
    /// They are told that it is not what the endpoint takes, and no more: for a body of which a word may be a secret.
    Withheld,
}

/// Reads `body`, that of the request for what was `asked`, as the JSON of a `T`, which is what the endpoint takes. What to send is `fix`, whichever way the body is wrong, and `why` says how much is told of it.
///
/// # Errors
///
/// `bad_request` where the body is no JSON, and, as [`misshapen`] says it, where it is JSON and no `T`; where `why` is withheld, the two are refused in one sentence.
pub fn json<T: DeserializeOwned>(
    asked: &Asked,
    body: &[u8],
    why: Why,
    fix: &str,
) -> Result<T, Stop> {
    serde_json::from_slice(body).map_err(|error| {
        let name = asked.command();
        let message = match why {
            Why::Withheld => format!("The body is not what `{name}` takes."),
            Why::Told if error.is_data() => return misshapen(asked, &error.to_string(), fix),
            Why::Told => format!("The body of the `{name}` is no JSON: {error}."),
        };
        Stop::new(Code::BadRequest, &message, fix)
    })
}

/// Returns the refusal of a body that is JSON and is not what the endpoint takes that was `asked`, for the reason `why`, in the words of what read it, with `…` in the place of each text that they say back between quotation marks, and with `fix`, which says what to send. It is for a context that reads the body's value further itself, as [`json`] does for every other.
#[must_use]
pub fn misshapen(asked: &Asked, why: &str, fix: &str) -> Stop {
    let (name, why) = (asked.command(), without_texts(why));
    let message = format!("The body is not what `{name}` takes: {why}.");
    Stop::new(Code::BadRequest, &message, fix)
}

/// Returns `why`, what a reader of JSON says of a value that it does not take, with `…` in the place of each text that it says back between quotation marks: one that stands where another sort of value is asked. Whoever puts a text in the wrong place may put there a token, a key or the words of a card, and no refusal holds any of them. A name in a name's place, a field's, a word of a closed set or an id, the reader writes otherwise, and it is said back, so that whoever misspelt it sees it.
fn without_texts(why: &str) -> String {
    let mut said = String::new();
    let mut within = false;
    let mut letters = why.chars();
    while let Some(letter) = letters.next() {
        match (within, letter) {
            (false, '"') => said.push_str("\"…"),
            (true, '"') => said.push('"'),
            // What follows is written out of its own meaning, a quotation mark of the text's own among it.
            (true, '\\') => drop(letters.next()),
            (false, letter) => said.push(letter),
            (true, _) => {}
        }
        within ^= letter == '"';
    }
    said
}
