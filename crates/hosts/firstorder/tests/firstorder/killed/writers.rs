// SPDX-License-Identifier: Apache-2.0
//! The writers that send to the program while the test kills it: each a thread of the test's own, sending its script's calls through the client one after another, and telling the test before each call and what each met.

use std::sync::mpsc::{Receiver, Sender};

use client::{Client, Http, Read, Server, Stop};
use serde_json::json;
use wire::board::{self, CardId, CommandKey, Committed};

use crate::running::WAIT;

/// One call of a writer's: the card that it acts on, the command, and the key that it is sent under.
#[derive(Clone, Debug)]
pub(super) struct Call {
    /// The card that the command acts on: for a create, the card that it makes.
    pub(super) card: CardId,
    /// The command.
    command: Sent,
    /// The command's key.
    key: CommandKey,
}

/// What a writer tells the test: that it sends a call, or what the call met.
pub(super) enum Heard {
    /// The writer, by its number, sends its next call.
    Sending(usize),
    /// What its call met.
    Met(Box<Told>),
}

/// A writer's command: a create, which the client sends to no card, or another, sent to its card.
#[derive(Clone, Debug)]
enum Sent {
    /// A create.
    Create(board::Create),
    /// Any other command.
    To(board::Command),
}

/// What one writer's call met: the call, and what the program answered, or why nothing did.
pub(super) struct Told {
    /// The writer, by its number.
    pub(super) writer: usize,
    /// The call.
    pub(super) call: Call,
    /// What the command wrote, or the refusal: `away` where nothing answered.
    pub(super) answer: Result<Committed, Box<Stop>>,
}

/// What a writer sends, in order: on each of its cards, a create that the caller takes at once, so that the program moves none of them by itself, then a comment, an edit and a link.
struct Script {
    /// The writer's number, which every id and key of its calls holds.
    writer: usize,
    /// How many calls it has made.
    made: u64,
    /// The card that its last create made.
    card: Option<CardId>,
}

impl Script {
    /// Returns the script of the writer `writer`, before its first call.
    const fn new(writer: usize) -> Self {
        Self {
            writer,
            made: 0,
            card: None,
        }
    }

    /// Returns the writer's next call. It never hangs on what an earlier call met: every call of a round that nothing answered is sent again, and commits, before the next round begins.
    fn next(&mut self) -> Call {
        let (writer, n) = (self.writer, self.made);
        self.made += 1;
        let id = |part: u16| format!("{writer:08x}-{part:04x}-4000-8000-{n:012x}");
        let card = match (n % 4, self.card) {
            (0, _) | (_, None) => {
                let card: CardId = id(0).parse().unwrap();
                self.card = Some(card);
                card
            }
            (_, Some(card)) => card,
        };
        let (name, args) = match n % 4 {
            0 => {
                let create = json!({"id": card, "title": format!("Card {n} of writer {writer}"), "board": "fo", "tags": [], "take": true});
                return Call {
                    card,
                    command: Sent::Create(serde_json::from_value(create).unwrap()),
                    key: format!("killed-{writer}-{n}").parse().unwrap(),
                };
            }
            1 => (
                "comment",
                json!({"comment": id(1), "body": format!("Words {n}.")}),
            ),
            2 => ("edit", json!({"title": format!("Card {n}, edited")})),
            _ => (
                "link",
                json!({"link": id(2), "kind": "related", "target": {"form": "address", "locator": format!("https://example.com/threads/{n}")}}),
            ),
        };
        Call {
            card,
            command: Sent::To(
                serde_json::from_value(json!({"command": name, "args": args})).unwrap(),
            ),
            key: format!("killed-{writer}-{n}").parse().unwrap(),
        }
    }
}

/// Sends `call` through `client` once, and returns what the command wrote, or the refusal.
pub(super) fn sent(client: &Client<'_>, call: &Call) -> Result<Read<Committed>, Box<Stop>> {
    match &call.command {
        Sent::Create(create) => client.create(create, &call.key),
        Sent::To(command) => client.send(&call.card.to_string(), command, &call.key, None),
    }
}

/// Runs the writer `writer`: for each server that `orders` gives, sends its script's calls one after another, telling `told` before each and what each met after it, until one meets a refusal, which ends its round; it ends where `orders` gives none or closes.
pub(super) fn writer(writer: usize, orders: &Receiver<Option<Server>>, told: &Sender<Heard>) {
    let mut script = Script::new(writer);
    while let Ok(Some(server)) = orders.recv() {
        let http = Http::new(Ok(server), WAIT);
        let client = Client::new(&http);
        loop {
            let call = script.next();
            if told.send(Heard::Sending(writer)).is_err() {
                return;
            }
            let answer = sent(&client, &call).map(|read| read.value);
            let refused = answer.is_err();
            if told
                .send(Heard::Met(Box::new(Told {
                    writer,
                    call,
                    answer,
                })))
                .is_err()
                || refused
            {
                break;
            }
        }
    }
}
