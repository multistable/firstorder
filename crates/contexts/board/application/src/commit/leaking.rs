// SPDX-License-Identifier: Apache-2.0
//! What a command that a caller sends may not hold: a credential. Every text of the command, and its key, is read before anything else is done with it, and a command that holds a credential is refused in a sentence that says of which form it is and where it stands, and never what stands there. In `ours`, the program's own tokens, whose form is no mechanism's to know.

mod ours;

use credential_text::found;
use serde_json::{Map, Value, json};
use wire::{Code, Refusal};

use super::{Sender, Sent};

/// The place of a command's key among its texts. Every other place is a JSON pointer, which begins with `/`.
const KEY: &str = "key";

/// A credential that a text holds, by its form and its place, and never by its characters.
struct Held {
    /// The name of its form, for a program to branch on.
    form: &'static str,
    /// What the text that holds it is said to do, for a sentence.
    said: String,
    /// The place of its first character in the text, the text's own first being 1.
    from: usize,
    /// The place of its last character.
    to: usize,
}

/// Returns whether `text` holds a credential: a token of this program's, or one of a form that `credential_text` lists. A context above asks it of a text that it keeps in no command.
#[must_use]
pub fn leaks(text: &str) -> bool {
    !held(text).is_empty()
}

/// Returns each credential that `text` holds, in the order of their places.
fn held(text: &str) -> Vec<Held> {
    let mut held = ours::held(text);
    held.extend(found(text).into_iter().map(|found| Held {
        form: found.form.name(),
        said: format!("reads as holding {}", found.form.said()),
        from: found.from,
        to: found.to,
    }));
    held.sort_by_key(|held| held.from);
    held
}

/// Refuses `leak` what `sender` sent, where a text of the command, or its key, holds a credential, whoever they are, and writes the one log line of it, `board.leak`, which names the organisation, the card, the actor and the form of the first, and nothing else. The refusal says the first of them, and its `details` each one, by its place in the command, the places of its first and last characters there, and its form.
pub(super) fn unleaking(sender: &Sender<'_>, sent: &Sent<'_>) -> Result<(), Box<Refusal>> {
    let command = json!(sent.command);
    let mut leaks = Vec::new();
    // What a caller writes of a command is its arguments, which stand beside its name.
    walked(command.get("args").unwrap_or(&command), "", &mut leaks);
    let in_key = held(sent.key.as_str()).into_iter();
    leaks.extend(in_key.map(|held| (KEY.to_owned(), held)));
    let Some((place, first)) = leaks.first() else {
        return Ok(());
    };
    tracing::info!(
        event = "board.leak",
        outcome = "refused",
        org = %sender.organisation,
        card = %sent.card.id(),
        actor = %sender.caller.actor(),
        form = first.form
    );
    let what = if place == KEY {
        KEY.to_owned()
    } else {
        format!("`{place}`")
    };
    let Held {
        form: _,
        said,
        from,
        to,
    } = first;
    let message = format!(
        "The command's {what} {said}, at its characters {from} to {to}. The command was not taken, and the board kept nothing of it."
    );
    let each: Value = leaks
        .iter()
        .map(|(place, held)| {
            json!({ "field": place, "from": held.from, "to": held.to, "form": held.form })
        })
        .collect();
    let details = Map::from_iter([("found".to_owned(), each)]);
    Err(Box::new(
        Refusal::new(Code::Leak, &message).with_details(details),
    ))
}

/// Puts into `leaks` each credential that a text of `value` holds, at any depth, with the JSON pointer of that text, which `place` begins: so that a field that a command is given later is read too. The name of a field is the program's own, and holds nothing of a caller's.
fn walked(value: &Value, place: &str, leaks: &mut Vec<(String, Held)>) {
    match value {
        Value::String(text) => {
            leaks.extend(held(text).into_iter().map(|held| (place.to_owned(), held)));
        }
        Value::Array(values) => {
            for (at, value) in values.iter().enumerate() {
                walked(value, &format!("{place}/{at}"), leaks);
            }
        }
        Value::Object(fields) => {
            for (name, value) in fields {
                walked(value, &format!("{place}/{name}"), leaks);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}
