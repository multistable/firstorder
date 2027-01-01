// SPDX-License-Identifier: Apache-2.0
//! `ask show`: one ask whole, by its id, from the view of the card that it stands on, which holds every ask of the card, so that no endpoint of its own answers it.

use std::collections::BTreeMap;

use client::{Client, Read, Stop};
use wire::board::{AskId, AskKind, AskView, CardView};
use wire::{Code, Effect, Envelope, Level, NextAction, Open, Param};

use crate::answers::{Answer, Program, misread};
use crate::card::asks::answer::CARD_ANSWER;
use crate::card::{NAMING_AN_ASK, ask_of, called, of_the_turn, show};
use crate::commands::Command;
use crate::words::{Form, Given, Place, Places, Unread};

/// One ask, whole.
pub(crate) const ASK_SHOW: Command = Command {
    words: "ask show",
    says: "Show one ask whole, the one of `--ask`, by its id, on the card named after these words, by its id or the card's key: whom it is for, who asked it, its question and its options, unless they are private and you may not read them, what the asker needs and whether the card waits on it, when it was shown, and, once it is settled, how, by whom and when, with the option and the words that answered it or why it was withdrawn, unless those are private and you may not read them.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::One,
    examples: &["ask show ABC-1 --ask 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f"],
    given: "and one card with `--ask`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[NAMING_AN_ASK],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `ask show` with what its form read of the words after its own, one card and `--ask`: the ask as the server wrote it in the card's view; or the refusal whole, of the read of the card, or `no_ask` where the card holds no ask of that id.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<AskView>> {
    let &[card] = given.places.as_slice() else {
        return misread(&ASK_SHOW, &Unread::Places(given.places.len()));
    };
    let Some(ask) = given.value(NAMING_AN_ASK.name) else {
        return misread(&ASK_SHOW, &Unread::Missing(NAMING_AN_ASK.name));
    };
    let ask = match ask_of(ask) {
        Ok(ask) => ask,
        Err(unread) => return misread(&ASK_SHOW, &unread),
    };
    let shown = Client::new(program.transport)
        .card(card)
        .and_then(|view| picked(view, ask).ok_or_else(|| Box::new(no_ask(card, ask))));
    let next = shown
        .as_ref()
        .ok()
        // No turn answers an ask: a person does.
        .filter(|_| of_the_turn(program).is_none())
        .and_then(|shown| answering(card, &shown.value))
        .unwrap_or_else(|| show(card));
    called(
        program,
        &ASK_SHOW,
        card,
        shown,
        ASK_SHOW.args(given),
        vec![next],
        ASK_SHOW.again(given),
    )
}

/// Returns the ask `ask` of `view`, as it is read there and as the server wrote it; none where the card holds no ask of that id.
fn picked(view: Read<CardView>, ask: AskId) -> Option<Read<AskView>> {
    let Read { value, written } = view;
    let place = value.asks.iter().position(|held| held.ask == ask)?;
    let written = written.get("asks")?.get(place)?.clone();
    let value = value.asks.into_iter().nth(place)?;
    Some(Read { value, written })
}

/// The refusal of `ask`, an id of no ask that `card` holds.
fn no_ask(card: &str, ask: AskId) -> Stop {
    Stop::new(
        Code::NoAsk,
        &format!("The card `{card}` has no ask of the id `{ask}`."),
        "Give `--ask` the id of an ask that the card holds, as `card show` of the card gives it under `asks`.",
    )
}

/// Returns `card answer` of `ask`, on `card`, as a next action: with an option that its caller chooses among its own, or, where it offers none, with words of theirs. None where it is settled, where its words are not shown, and where it is no question, since a laptop's token answers nothing else, and nobody answers an ask that holds an agent's words.
fn answering(card: &str, ask: &AskView) -> Option<NextAction> {
    let put = ask.put.as_ref().filter(|_| ask.settled.is_none())?;
    match put.kind {
        Open::Known(AskKind::Question) => {}
        Open::Known(AskKind::Acceptance | AskKind::Signoff | AskKind::Trial | AskKind::Held)
        | Open::Unknown(_) => return None,
    }
    let keys = put.options.iter().map(|option| option.key.to_string());
    let keys: Vec<String> = keys.collect();
    let (name, choices, takes) = if keys.is_empty() {
        ("words", None, "The answer, in words.")
    } else {
        (
            "option",
            Some(keys),
            "The key of the option to answer with.",
        )
    };
    let param = Param {
        choices,
        description: Some(takes.to_owned()),
        ..Param::default()
    };
    let line = CARD_ANSWER.with(&[
        card,
        NAMING_AN_ASK.name,
        &ask.ask.to_string(),
        &format!("--{name}"),
    ]);
    Some(NextAction {
        params: Some(BTreeMap::from([(name.to_owned(), param)])),
        ..NextAction::literal(&format!("{line} <{name}>"), CARD_ANSWER.says)
    })
}
