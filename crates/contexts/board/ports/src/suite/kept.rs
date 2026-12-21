// SPDX-License-Identifier: Apache-2.0
//! The clauses of what a key holds that this program did not write: a newer program's refusal or command, which reads as it came, and what is not in the published form, which is `Corrupt`; and the longest key.

use serde_json::Value;
use wire::board::{CardId, Command, Note, Receipt};
use wire::{Code, Open, Refusal};

use crate::suite::given::{card, case, sure};
use crate::suite::receipts::{actor, kept, key, sent, under};
use crate::suite::{ByHand, Stores};
use crate::{KeptReceipt, Store};

/// A command that this program knows, as a program writes it.
const NOTE: &str = r#"{"command":"note","args":{"text":"Ran the tests."}}"#;

/// A committed command's receipt, as a program writes it.
const COMMITTED: &str =
    r#"{"committed":{"card":"00000000-0000-0000-0000-000000000001","revision":3,"seqs":[7,8]}}"#;

/// A refusal of a code that a newer program wrote is read from the key that holds it, and written back under another key with that code, its class and whether to retry as they were written.
///
/// Scenario: by hand, a key of the actor 1 holds a command of this program's, sent to the card 1, and the receipt of a refusal of the code `overdrawn`, of the class `conflict`, not worth trying again. A unit reads it; another keeps what was read under a second key, and a third reads that.
///
/// Expected behavior:
/// - the first key reads the command and a refusal of a code that this program does not know, with its message, exiting as a conflict does and not worth trying again;
/// - the second key reads the same card, command and receipt, and its receipt is written as the first's was, word for word.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_kept_refusal_of_a_newer_code_is_read_and_written_back_with_it<S: Stores>(
    stores: &S,
) {
    let refused =
        r#"{"refused":{"code":"overdrawn","class":"conflict","message":"m","retryable":false}}"#;

    let (read, again) = read_and_written_back(stores, "overdrawn", refused).await;

    let refusal = refusal(read.as_ref());
    assert_eq!(command(read.as_ref()), Some(note()));
    assert_eq!(
        refusal.as_ref().map(|refusal| (
            newer(&refusal.code()),
            refusal.to_string(),
            refusal.exit(),
            refusal.retryable()
        )),
        Some((true, "m".to_owned(), 4, false))
    );
    assert_eq!(again.as_ref().map(written), Some(as_written(refused)));
    assert_eq!(again.map(kept_whole), read.map(kept_whole));
}

/// A refusal of a code and a class that a newer program wrote is read, and written back with both as they were written.
///
/// Scenario: by hand, a key of the actor 1 holds a command of this program's, sent to the card 1, and the receipt of a refusal of the code `overdrawn` and the class `overdue`, neither of which this program knows. A unit reads it; another keeps what was read under a second key, and a third reads that.
///
/// Expected behavior:
/// - the first key reads the command and a refusal of a code that this program does not know, with its message, exiting 1, as for a class that this program does not know;
/// - the second key reads the same card, command and receipt, and its receipt is written as the first's was, word for word.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_kept_refusal_of_a_newer_class_is_read_and_written_back_with_it<S: Stores>(
    stores: &S,
) {
    let refused =
        r#"{"refused":{"code":"overdrawn","class":"overdue","message":"m","retryable":false}}"#;

    let (read, again) = read_and_written_back(stores, "overdue", refused).await;

    let refusal = refusal(read.as_ref());
    assert_eq!(command(read.as_ref()), Some(note()));
    assert_eq!(
        refusal.as_ref().map(|refusal| (
            newer(&refusal.code()),
            refusal.to_string(),
            refusal.exit()
        )),
        Some((true, "m".to_owned(), 1))
    );
    assert_eq!(again.as_ref().map(written), Some(as_written(refused)));
    assert_eq!(again.map(kept_whole), read.map(kept_whole));
}

/// A command of a name that a newer program wrote is read from the key that holds it as a command that this program does not know, with its receipt.
///
/// Scenario: by hand, a key of the actor 1 holds the command `newer-command`, with empty arguments, sent to the card 1, and a committed command's receipt; a unit reads the key.
///
/// Expected behavior:
/// - the key reads the card 1, a command that this program does not know, and the receipt as it was written.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_kept_command_of_a_newer_name_reads_as_unknown<S: Stores>(stores: &S) {
    let store = stores.store();
    let newer_command = r#"{"command":"newer-command","args":{}}"#;
    stores
        .write_by_hand(by_hand("newer-command", newer_command, COMMITTED))
        .await;

    let read = under(&store, actor(1), "newer-command").await;

    let [(_, committed), _] = sent();
    assert_eq!(
        read.map(|kept| (kept.card, unknown(&kept.command), kept.receipt)),
        Some((card(1), true, committed))
    );
}

/// A command of a name that this program knows, which it does not read, is read from the key that holds it as a command that this program does not know, as it came, with its receipt: a newer program may have kept it, with a value from a set that has grown since.
///
/// Scenario: by hand, three keys of the actor 1 each hold a command sent to the card 1 and a committed command's receipt: a `move` to a role that this program does not know, a `close` in a way that it does not know, and a `note` whose text is under a field that it does not know; a unit reads each key.
///
/// Expected behavior:
/// - each key reads the card 1, a command that this program does not know, which holds what was written, and the receipt as it was written.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_kept_command_of_a_known_name_that_does_not_read_is_unknown<S: Stores>(stores: &S) {
    let store = stores.store();
    let rows = [
        ("newer-role", r#"{"command":"move","args":{"to":"newer"}}"#),
        (
            "newer-closing",
            r#"{"command":"close","args":{"how":"newer"}}"#,
        ),
        (
            "other-arguments",
            r#"{"command":"note","args":{"words":"Ran the tests."}}"#,
        ),
    ];
    for (text, command) in rows {
        stores
            .write_by_hand(by_hand(text, command, COMMITTED))
            .await;
    }

    let mut read = Vec::new();
    for (text, _) in rows {
        read.push(under(&store, actor(1), text).await.map(kept_whole));
    }

    let [(_, committed), _] = sent();
    assert_eq!(
        read,
        rows.map(|(_, command)| Some((
            card(1),
            Open::Unknown(as_written(command)),
            committed.clone()
        )))
        .to_vec()
    );
}

/// What a key holds that is not in the published form of a command and its receipt is `Corrupt`: a receipt of neither of its shapes, a refusal with no message, text that is no JSON, a refusal of a code that this program knows which says another class, and a command that does not name itself, with no name or with one that is no text.
///
/// Scenario: by hand, six keys of the actor 1 each hold one of those, beside a command or a receipt that reads; a unit reads each key.
///
/// Expected behavior:
/// - each read is `Corrupt`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn what_a_key_holds_out_of_the_published_form_is_corrupt<S: Stores>(stores: &S) {
    let store = stores.store();
    let rows = [
        ("no-shape", NOTE, r#"{"answered":{}}"#),
        (
            "no-message",
            NOTE,
            r#"{"refused":{"code":"overdrawn","class":"conflict","retryable":false}}"#,
        ),
        ("no-json", NOTE, "not json"),
        (
            "class-apart",
            NOTE,
            r#"{"refused":{"code":"stale","class":"transient","message":"m","retryable":true}}"#,
        ),
        (
            "no-name",
            r#"{"args":{"text":"Ran the tests."}}"#,
            COMMITTED,
        ),
        (
            "name-no-text",
            r#"{"command":7,"args":{"text":"Ran the tests."}}"#,
            COMMITTED,
        ),
    ];
    for (text, command, receipt) in rows {
        stores.write_by_hand(by_hand(text, command, receipt)).await;
    }

    let mut found = Vec::new();
    for (text, _, _) in rows {
        let unit = sure(store.begin().await, "begin");
        let failure = store.receipt(unit, actor(1), &key(text)).await.err();
        found.push((text, case(failure.as_ref())));
    }

    assert_eq!(
        found,
        rows.map(|(text, _, _)| (text, Some("Corrupt"))).to_vec()
    );
}

/// A key of 255 characters, the longest, is kept and read back whole.
///
/// Scenario: a unit keeps a committed command's receipt under a key of the actor 1 of 255 characters, a run of every visible ASCII character in turn; a later unit reads the key.
///
/// Expected behavior:
/// - the key reads the card, the command and the receipt that were kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_key_of_255_characters_is_kept_and_read_back<S: Stores>(stores: &S) {
    let store = stores.store();
    let longest: String = (b'!'..=b'~').cycle().take(255).map(char::from).collect();
    let [(command, committed), _] = sent();
    kept(
        &store,
        actor(1),
        &key(&longest),
        card(1),
        &command,
        &committed,
    )
    .await;

    let read = under(&store, actor(1), &longest).await;

    assert_eq!(longest.len(), 255);
    assert_eq!(
        read.map(|kept| (kept.card, kept.command, kept.receipt)),
        Some((card(1), Open::Known(command), committed))
    );
}

/// Writes by hand, under the actor 1's key `text`, `command` sent to the card 1 and `receipt`, reads it, keeps what it read under the key `text` and `-again`, and returns what each key reads.
async fn read_and_written_back<S: Stores>(
    stores: &S,
    text: &str,
    receipt: &str,
) -> (Option<KeptReceipt>, Option<KeptReceipt>) {
    let store = stores.store();
    stores.write_by_hand(by_hand(text, NOTE, receipt)).await;
    let read = under(&store, actor(1), text).await;
    let again = format!("{text}-again");
    if let Some(KeptReceipt {
        card,
        command: Open::Known(command),
        receipt,
        at: _,
    }) = &read
    {
        kept(&store, actor(1), &key(&again), *card, command, receipt).await;
    }
    (read, under(&store, actor(1), &again).await)
}

/// Returns the receipt that `kept` holds, as this program writes it.
fn written(kept: &KeptReceipt) -> Value {
    sure(
        serde_json::to_value(&kept.receipt),
        "a receipt's written form",
    )
}

/// Returns `text`, a receipt or a command as a program wrote it, read as JSON.
fn as_written(text: &str) -> Value {
    sure(serde_json::from_str(text), "a kept text")
}

/// Returns what `kept` holds but its time: the card, the command and the receipt.
fn kept_whole(kept: KeptReceipt) -> (CardId, Open<Command>, Receipt) {
    (kept.card, kept.command, kept.receipt)
}

/// Returns the row that the actor 1's key `text` holds by hand: `command` sent to the card 1, and `receipt`.
fn by_hand(text: &str, command: &str, receipt: &str) -> ByHand {
    ByHand::Kept {
        actor: actor(1),
        key: key(text),
        card: card(1),
        command: command.to_owned(),
        receipt: receipt.to_owned(),
    }
}

/// Returns the command that [`NOTE`] writes.
fn note() -> Command {
    Command::Note(Note {
        text: "Ran the tests.".to_owned(),
    })
}

/// Returns the command that `read` holds, where this program knows it.
fn command(read: Option<&KeptReceipt>) -> Option<Command> {
    read.and_then(|kept| match &kept.command {
        Open::Known(command) => Some(command.clone()),
        Open::Unknown(_) => None,
    })
}

/// Returns the refusal that the receipt of `read` holds.
fn refusal(read: Option<&KeptReceipt>) -> Option<Refusal> {
    read.and_then(|kept| kept.receipt.clone().answer().err())
        .map(|refusal| *refusal)
}

/// Returns whether `code` is one that a newer program wrote.
const fn newer(code: &Open<Code>) -> bool {
    match code {
        Open::Known(_) => false,
        Open::Unknown(_) => true,
    }
}

/// Returns whether `command` is one that a newer program wrote.
const fn unknown(command: &Open<Command>) -> bool {
    match command {
        Open::Known(_) => false,
        Open::Unknown(_) => true,
    }
}
