// SPDX-License-Identifier: Apache-2.0
//! What the client reads of what answered a call: an envelope, whole whatever its code; or, where nothing answered or the answer is no envelope, what the transport says.

use std::cell::RefCell;

use firstorder_client::{Call, Client, Response, Stop, Transport};
use serde_json::{Value, json};
use wire::board::{CardView, Committed};
use wire::{Code, Envelope, Open, Refusal, Sample};

/// A transport that answers each call with what it was given, and keeps how many calls it carried.
struct Answering {
    /// What it answers.
    answer: Result<Response, Box<Stop>>,
    /// How many calls it carried.
    calls: RefCell<usize>,
}

impl Transport for Answering {
    fn call(&self, _: &Call<'_>) -> Result<Response, Box<Stop>> {
        *self.calls.borrow_mut() += 1;
        self.answer.clone()
    }
}

/// Returns the transport that answers `body`, with `unread` as what the client says where it is no envelope.
fn answering(body: &[u8], unread: &Stop) -> Answering {
    Answering {
        answer: Ok(Response {
            body: body.to_vec(),
            unread: unread.clone(),
        }),
        calls: RefCell::new(0),
    }
}

/// Returns the stop that a transport says of an answer that is no envelope, in these tests.
fn unread() -> Stop {
    Stop {
        refusal: Box::new(Refusal::new(
            Code::Usage,
            "What answered is not the server.",
        )),
        fix: Some("Name the server's address.".to_owned()),
    }
}

/// Returns the first of the samples of `T`.
fn sample<T: Sample>() -> T {
    T::samples().remove(0)
}

/// Returns the codes that the published language knows, as its contract lists them.
fn codes() -> Vec<Code> {
    let contract: Value =
        serde_json::from_str(include_str!("../../../../../contracts/card-view.json")).unwrap();
    let names = contract["$defs"]["Code"]["examples"].as_array().unwrap();
    assert_ne!(names.len(), 0);
    names
        .iter()
        .map(|name| serde_json::from_value(name.clone()).unwrap())
        .collect()
}

/// Every refusal that the server writes crosses the client whole: its code, its class, whether to retry, its sentence and its fix, and so the exit status that its class gives.
///
/// Scenario: for each code that the published language knows, the server's envelope refusing with it, its sentence and its fix, is read by the client, once.
///
/// Expected behavior:
/// - the client answers that refusal and that fix, each as written, after one call;
/// - its exit status is its code's class's.
#[test]
fn every_code_crosses_the_client_whole() {
    for code in codes() {
        let refusal = Refusal::new(code, "The server's own sentence.");
        let envelope =
            Envelope::<()>::refused("card", refusal.clone(), "The server's own fix.", Vec::new());
        let transport = answering(&serde_json::to_vec(&envelope).unwrap(), &unread());

        let stop = Client::new(&transport).card("ABC-1").unwrap_err();

        let expected = Stop {
            refusal: Box::new(refusal),
            fix: Some("The server's own fix.".to_owned()),
        };
        assert_eq!(*stop, expected, "{code:?}");
        assert_eq!(stop.refusal.exit(), code.class().exit(), "{code:?}");
        assert_eq!(*transport.calls.borrow(), 1, "{code:?}");
    }
}

/// A reader keeps what it does not know: a refusal of a newer program, with a code, a class and a field that this program has never seen, beside the error and inside it, is read with them as they came, and its exit status is a bug's; a card of a newer program, with a role and a field unknown here, is read.
///
/// Scenario: the client reads a refusal whose code is `not_thought_of_yet` and class `not_classed_yet`, with a field `newer` beside its error and a field `hint` inside it; and the card view of the samples with its role `reviewing` and a field `newer`.
///
/// Expected behavior:
/// - the refusal's code and class are read as they came, and its exit status is 1, as for a bug;
/// - written again, the refusal is the error as it came, `hint` with it;
/// - the card is read, its role the unknown `reviewing`, and written again as it came, the field `newer` with it.
#[test]
fn a_reader_keeps_what_it_does_not_know() {
    let refused = json!({
        "ok": false,
        "command": "card",
        "error": {
            "code": "not_thought_of_yet",
            "class": "not_classed_yet",
            "message": "A newer program's sentence.",
            "retryable": false,
            "hint": {"try": "later"},
        },
        "fix": "A newer program's fix.",
        "next_actions": [],
        "newer": true,
    });
    let transport = answering(&serde_json::to_vec(&refused).unwrap(), &unread());

    let stop = Client::new(&transport).card("ABC-1").unwrap_err();

    assert_eq!(stop.refusal.exit(), 1);
    let written = serde_json::to_value(&stop.refusal).unwrap();
    assert_eq!(written, refused["error"]);

    let mut view = serde_json::to_value(sample::<CardView>()).unwrap();
    view["role"] = json!("reviewing");
    view["newer"] = json!({"what": "a field of a newer program"});
    let answered = json!({"ok": true, "command": "card", "result": view, "next_actions": []});
    let transport = answering(&serde_json::to_vec(&answered).unwrap(), &unread());

    let card = Client::new(&transport).card("ABC-1").unwrap();

    assert_eq!(
        card.value.role,
        serde_json::from_value::<Open<_>>(json!("reviewing")).unwrap()
    );
    assert_eq!(serde_json::to_value(&card).unwrap(), view);
}

/// An answer that is no envelope is what the transport says of it, and so is a call that nothing answered: the client reads no status.
///
/// Scenario: the client reads a page that is no JSON, an envelope that holds both a result and an error, one that holds neither, one whose `ok` says the other, and the answer of a command where a card was asked for; then a call that nothing answered.
///
/// Expected behavior:
/// - each answer is the transport's stop for an answer that is no envelope;
/// - the call that nothing answered is the transport's refusal of it.
#[test]
fn what_is_no_envelope_is_what_the_transport_says() {
    let committed = serde_json::to_value(sample::<Committed>()).unwrap();
    let error =
        json!({"code": "no_card", "class": "not_found", "message": "No card.", "retryable": false});
    let pages = [
        b"<html>Not the server</html>".to_vec(),
        serde_json::to_vec(&json!({"ok": true, "command": "card", "result": committed, "error": error, "next_actions": []})).unwrap(),
        serde_json::to_vec(&json!({"ok": true, "command": "card", "next_actions": []})).unwrap(),
        serde_json::to_vec(&json!({"ok": false, "command": "card", "result": committed, "next_actions": []})).unwrap(),
        serde_json::to_vec(&json!({"ok": true, "command": "move", "result": committed, "next_actions": []})).unwrap(),
    ];
    for page in pages {
        let transport = answering(&page, &unread());

        let stop = Client::new(&transport).card("ABC-1").unwrap_err();

        assert_eq!(*stop, unread(), "{}", String::from_utf8_lossy(&page));
    }

    let away = Stop {
        refusal: Box::new(Refusal::new(Code::Away, "Nothing answered.")),
        fix: Some("Send it again.".to_owned()),
    };
    let transport = Answering {
        answer: Err(Box::new(away.clone())),
        calls: RefCell::new(0),
    };

    assert_eq!(*Client::new(&transport).card("ABC-1").unwrap_err(), away);
}
