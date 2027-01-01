// SPDX-License-Identifier: Apache-2.0
//! What a part of the host answers when it cannot do what a command asks of it: the refusal, and what to do about it, and the one way that the parts and the host make it.

use client::REPORT;
use serde_json::{Map, Value};
use wire::{Code, Envelope, NextAction, Refusal};

use crate::commands::Command;
use crate::describe::offered;

/// Why a part of the host could not do what a command asked of it, as the command then answers: its refusal, and what to do about it. Each part answers with this one value, and so does each reader of a command's own words, so that a command hands it on as it came; the client's `Stop` is what a call answers.
#[derive(Debug)]
pub struct Refused {
    /// The refusal.
    pub refusal: Refusal,
    /// What to do about it, as instructions.
    pub fix: String,
}

impl Refused {
    /// Returns the refusal `code`, with its `message`, and `fix`, what to do about it: the one way that a part makes the value that it answers, beside [`of`](Self::of), [`usage`](Self::usage) and [`bug`](Self::bug).
    #[must_use]
    pub fn new(code: Code, message: &str, fix: &str) -> Box<Self> {
        Self::of(Refusal::new(code, message), fix)
    }

    /// Returns `refusal`, as it was made, with `fix`: one that a reader of the program's words gave, or one that a part made with its finer cause.
    #[must_use]
    pub fn of(refusal: Refusal, fix: &str) -> Box<Self> {
        Box::new(Self {
            refusal,
            fix: fix.to_owned(),
        })
    }

    /// Returns the refusal `usage`, with its `message` and its `fix`: what the caller gave is what is wrong.
    #[must_use]
    pub fn usage(message: &str, fix: &str) -> Box<Self> {
        Self::new(Code::Usage, message, fix)
    }

    /// Returns the refusal `bug`, with its `message`, whose fix is to report it, the client's [`REPORT`], as [`Stop::bug`](client::Stop::bug) makes the client's own. A bug that the caller can mend itself, as a machine with no roots of trust, is made by [`new`](Self::new), with its own fix.
    #[must_use]
    pub fn bug(message: &str) -> Box<Self> {
        Self::new(Code::Bug, message, REPORT)
    }

    /// Returns this refusal with `facts` as its details, each under its key, so that a caller reads them there and not out of its message.
    #[must_use]
    pub fn told<const N: usize>(self: Box<Self>, facts: [(&str, Value); N]) -> Box<Self> {
        let details: Map<String, Value> = facts
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect();
        let Self { refusal, fix } = *self;
        Box::new(Self {
            refusal: refusal.with_details(details),
            fix,
        })
    }

    /// Returns the envelope of `command`, which ran with `args` and was refused by a part with this refusal and its fix: with `again`, the line run again, offered first where running it again may mend the refusal, and then `describe`. It is the one way that a command answers what a part refused, but three, which offer what they send their caller to by [`offering`](Self::offering), and then `describe`: `org create` where it is refused `answer_lost`, which offers `org list`; `smoke`, which offers what closes the card that it left open, and the lines of that card; and `doctor`, which offers the command that mends what it found.
    pub(crate) fn envelope<R>(
        self: Box<Self>,
        command: &Command,
        args: Map<String, Value>,
        again: Option<NextAction>,
    ) -> Envelope<R> {
        let next = offered(&self.refusal, again);
        self.offering(command, args, next)
    }

    /// Returns the envelope of `command`, which ran with `args` and was refused with this refusal and its fix, with `next` to run next.
    pub(crate) fn offering<R>(
        self: Box<Self>,
        command: &Command,
        args: Map<String, Value>,
        next: Vec<NextAction>,
    ) -> Envelope<R> {
        let Self { refusal, fix } = *self;
        Envelope::refused(&command.line(), refusal, &fix, next).with_args(args)
    }
}
