// SPDX-License-Identifier: Apache-2.0
//! `token end`: a token ended before its time, by its id, as the server then answers it.

use client::{Client, Read};
use wire::access::{TokenId, TokenView};
use wire::{Effect, Envelope, Level, NextAction};

use super::list::TOKEN_LIST;
use crate::answers::{Answer, Program, ended, misread};
use crate::card::{an_id, id_of};
use crate::commands::Command;
use crate::words::{Form, Given, Place, Places, Unread, Written};

/// The end of one token.
pub(crate) const TOKEN_END: Command = Command {
    words: "token end",
    says: "End a token before its time, the one named after these words by its id, never by its text, so that whoever lost a laptop, or fears that somebody else holds a token, shuts it out: whatever shows it from then on is refused, nothing makes it good again, and a call that it had begun runs to its end, but a pool's claim that waits is handed nothing more. Give it as it then stands; one that has ended already is given so too. Your own, the one that you call by among them, you end whatever you may do, and no command gives you another in its place but `up` on this machine's own server, so where your organisation's people do not sign in from a browser, you are let in no more once you end your last one; another person's, a pool's and an automation's are ended by whoever holds `admin` at the organisation, signed in from a browser, or by an automation, and by no laptop. Before you end a pool's, let what its runner runs come to its end, unless somebody else holds the token: a pool is given one token, as it is made, and no request gives it another yet, so its runner then stops for good; and where it is the first pool that the organisation made, no turn is claimed there from then on, since every turn is offered to that one. What was done by the token stays: the log says each write of a person or an automation but the making of a pool, by its actor, and no read.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Two,
    examples: &["token end 00000000-0000-4000-8000-000000000007"],
    given: "and one token, by its id",
    form: Form {
        places: Places::These(&[Place::written(TOKEN, ID)]),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// What the word by place names.
const TOKEN: &str = "token";

/// A token's id, as a word of a line, with where to find one: another word is never said back, since it may be a token's own text.
const ID: Written = an_id::<TokenId>("as `token list` gives it under `id`");

/// Answers `token end` with what its form read of the words after its own, one token by its id: the token as it then stands, whole as the server wrote it, and the line that lists those that are left; or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<TokenView>> {
    let &[token] = given.places.as_slice() else {
        return misread(&TOKEN_END, &Unread::Places(given.places.len()));
    };
    let token = match id_of(TOKEN, token, ID) {
        Ok(token) => token,
        Err(unread) => return misread(&TOKEN_END, &unread),
    };
    let token = Client::new(program.transport).end_token(token);
    ended(&TOKEN_END, given, token, |_| {
        [NextAction::literal(&TOKEN_LIST.line(), TOKEN_LIST.says)]
    })
}
