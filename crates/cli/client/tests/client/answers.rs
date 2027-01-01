// SPDX-License-Identifier: Apache-2.0
//! What the client reads of what answered a call: an envelope, whole whatever its code; or, where nothing answered or the answer is no envelope, what the transport says.

use firstorder_client::testing::Answering;
use firstorder_client::{Client, Response, Stop};
use serde_json::{Value, json};
use wire::board::{CardView, Committed};
use wire::{Class, Code, Envelope, Open, Refusal, Sample};

/// Returns the transport that answers one call with `body`, with `unread` as what the client says where it is no envelope.
fn answering(body: &[u8], unread: &Stop) -> Answering {
    Answering::new(vec![Ok(Response {
        status: 200,
        body: body.to_vec(),
        unread: unread.clone(),
    })])
}

/// Returns the stop that a transport says of an answer that is no envelope, in these tests.
fn unread() -> Stop {
    Stop::new(
        Code::Usage,
        "What answered is not the server.",
        "Name the server's address.",
    )
}

/// Returns the codes that the published language knows, as its contract lists them.
fn codes() -> Vec<Code> {
    let contract: Value =
        serde_json::from_str(include_str!("../../../../../contracts/refusal.json")).unwrap();
    let names = contract["$defs"]["Code"]["examples"].as_array().unwrap();
    assert_ne!(names.len(), 0);
    names
        .iter()
        .map(|name| serde_json::from_value(name.clone()).unwrap())
        .collect()
}

/// Every refusal that the server writes crosses the client whole: its code, its class, whether to retry, its finer cause, its sentence and its fix, and so the exit status that its class gives.
///
/// Scenario: for each code that the published language knows, the server's envelope refusing with it, its sentence, a finer cause and its fix, is read by the client, once.
///
/// Expected behavior:
/// - the client answers that refusal and that fix, each as written, after one call;
/// - its exit status is its code's class's.
#[test]
fn every_code_crosses_the_client_whole() {
    for code in codes() {
        let refusal = Refusal::new(code, "The server's own sentence.").with_reason("a_cause");
        let envelope =
            Envelope::<()>::refused("card", refusal.clone(), "The server's own fix.", Vec::new());
        let transport = answering(&serde_json::to_vec(&envelope).unwrap(), &unread());

        let stop = Client::new(&transport).card("ABC-1").unwrap_err();

        let expected = Stop::of(refusal, "The server's own fix.");
        assert_eq!(*stop, expected, "{code:?}");
        assert_eq!(stop.refusal.exit(), code.class().exit(), "{code:?}");
        assert_eq!(transport.calls().len(), 1, "{code:?}");
    }
}

/// A call may pass if it is made again, unchanged, where what stopped it passes, or where the program met a fault of its own; and after any other refusal it would be refused again.
///
/// Scenario: for each code that the published language knows, a call is refused with it; and then with a code of a newer program, once where the refusal says that the call may be tried again, and once where it says that it may not.
///
/// Expected behavior:
/// - the call may pass after each code of the class `transient`, `busy` and `away` among them, and after `bug`, and after no other code that is known;
/// - after one that is not known, it may pass where the refusal says so.
#[test]
fn a_call_may_pass_if_made_again_after_what_passes_and_after_a_bug() {
    let (may, may_not): (Vec<_>, Vec<_>) = codes()
        .into_iter()
        .partition(|code| Stop::new(*code, "Refused.", "A fix.").may_pass());
    let newer = [true, false].map(|again| {
        let refusal = json!({"code": "not_thought_of_yet", "message": "m", "retryable": again});
        Stop::of(serde_json::from_value(refusal).unwrap(), "A fix.").may_pass()
    });

    for code in [Code::Busy, Code::Away, Code::Bug] {
        assert!(may.contains(&code), "{code:?}");
    }
    let passes = |code: &Code| match code.class() {
        Class::Transient | Class::Bug => true,
        Class::NotFound
        | Class::Conflict
        | Class::Forbidden
        | Class::Unauthenticated
        | Class::Invalid
        | Class::Usage => false,
    };
    assert!(may.iter().all(passes), "{may:?}");
    assert!(!may_not.iter().any(passes), "{may_not:?}");
    assert_eq!(newer, [true, false]);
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

    let mut view = serde_json::to_value(CardView::sample()).unwrap();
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

/// An answer that is no envelope is what the transport says of it, and so is a call that nothing answered: the client reads no status of an envelope.
///
/// Scenario: the client reads a page that is no JSON, an envelope that holds both a result and an error, one that holds neither, one whose `ok` says the other, and the answer of a command where a card was asked for; then a call that nothing answered.
///
/// Expected behavior:
/// - each answer is the transport's stop for an answer that is no envelope;
/// - the call that nothing answered is the transport's refusal of it.
#[test]
fn what_is_no_envelope_is_what_the_transport_says() {
    let committed = serde_json::to_value(Committed::sample()).unwrap();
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

    let away = Stop::new(Code::Away, "Nothing answered.", "Send it again.");
    let transport = Answering::new(vec![Err(Box::new(away.clone()))]);

    assert_eq!(*Client::new(&transport).card("ABC-1").unwrap_err(), away);
}
