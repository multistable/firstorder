// SPDX-License-Identifier: Apache-2.0
//! `doctor`: whether the server is there, and whom it takes its caller for, asked by somebody whose command failed.
//!
//! It asks the server whether it is ready, and who its caller is, or, where a turn runs it, for that turn's card, since a turn's token opens no other read; and nothing else. [`CHECKS`] is the one list of what it looks at. A check is one entry of it, in a file of its own, which says what it found, or why it could read nothing. Here alone the lines are put together and the answer is judged by them, so that no check knows of another, but for what [`Known`] holds, and none hides another's lines. Where there is no server to call, no check is made, and the answer is that of any command that calls one.

mod credential;
mod server;

use client::Stop;
use wire::{
    Code, Doctor, DoctorCheck, DoctorLine, Effect, Envelope, Level, LineLevel, NextAction, Refusal,
    capital,
};

use crate::answers::{Answer, Program, ended};
use crate::commands::Command;
use crate::describe::offered;
use crate::refused::Refused;
use crate::words::{Choice, Flag, Form, Given, Places};

/// The server and the caller's credential looked at, each thing that was found a line.
pub(crate) const DOCTOR: Command = Command {
    words: "doctor",
    says: "Find out why another command failed: ask the server whether it answers and reaches its database, and whom it takes your credential for, and say each thing that was found as a line, with the command that mends it where there is one. `--check` makes one check alone. A line stands at `ok`, `warn`, `fail` or `not_known`, and the last, said where nothing could be read, is no sign that all is well. A check that finds a fault hides no other's lines: the line is then refused `not_well`, whose details hold them all, or, where no check found a fault and one could read nothing, `away` where the same line may read it later, and else as what it asked was refused. Run by a turn, it asks for that turn's card in place of whom your credential is taken for, since a turn's token opens no other read. Where no server is named, it is refused as any command that calls one is, with no line. It writes nothing, and never says the credential, nor a part of it.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Zero,
    examples: &["doctor", "doctor --check credential"],
    given: "and at most `--check` with the name of one check",
    form: Form {
        places: Places::These(&[]),
        flags: &[Flag::one_of("--check", NAMES)],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The names of the checks, of which the flag takes one.
const NAMES: Choice = Choice {
    valid: || CHECKS.iter().map(|check| check.name.to_owned()).collect(),
};

/// Every check, in the order in which they are told.
const CHECKS: &[Check] = &[server::SERVER, credential::CREDENTIAL];

/// What to do about a refusal where no line gives its own, as where the server that refused wrote none.
const READ_THEM: &str = "Read each line in the refusal's details, and mend what it says.";

/// What a check gives: each thing that it found, one at least, or why it could read nothing.
type Looked = Result<Vec<Found>, Box<Stop>>;

/// One check that `doctor` makes.
struct Check {
    /// Its name, which the flag takes and under which its lines are told.
    name: &'static str,
    /// What looks, with the parts of the program, whose transport calls a server, and with what the checks before it came to know, to which it adds.
    looks: fn(&Program<'_>, &mut Known) -> Looked,
}

/// What the checks that were made came to know that spares a later one its call.
#[derive(Default)]
struct Known {
    /// Whether the server said that it does not reach its database, in which it looks up whoever calls.
    no_database: bool,
}

/// One thing that a check found.
struct Found {
    /// The line that tells it.
    line: DoctorLine,
    /// What to do about it; none where there is nothing to do, or the server that refused wrote nothing of it.
    fix: Option<String>,
}

impl Found {
    /// Returns what was found at `level`: what it is `about`, and its sentence, `says`, with nothing to do about it.
    fn at(level: LineLevel, about: &str, says: String) -> Self {
        Self {
            line: DoctorLine {
                level,
                about: about.to_owned(),
                says,
                next: None,
            },
            fix: None,
        }
    }

    /// Returns this thing with `fix`, what to do about it, and `next`, the command that mends it, where the program has one.
    fn mended(self, fix: Option<String>, next: Option<NextAction>) -> Self {
        Self {
            line: DoctorLine { next, ..self.line },
            fix,
        }
    }

    /// Returns the one thing that is found of the check `name` where it could read nothing, in the words and with the fix of `stop`, which says why.
    fn unread(name: &str, stop: Stop) -> Self {
        let Stop { refusal, fix } = stop;
        let why = format!("{} could not be read: {refusal}", capital(name));
        Self::not_known(name, &why).mended(fix, None)
    }

    /// Returns the one thing that is found of the check `name` where it read nothing, since `why`, a sentence, says so.
    fn not_known(name: &str, why: &str) -> Self {
        let says = format!("{why} That is no sign that all is well.");
        Self::at(LineLevel::NotKnown, name, says)
    }
}

/// Answers `doctor` with what its form read of the words after its own: where there is no server to call, by the client's refusal, which says why, before any check; else it makes each check, or the one that the flag names, whatever another found, and gives what they found, or the refusal that [`refusal`] makes of it. A refusal's fix is what to do about each line, and it offers the command that mends each, and then what [`offered`] does.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Doctor> {
    if let Err(stop) = program.transport.server() {
        return ended(&DOCTOR, given, Err(stop), |_| None);
    }
    let named = given.value("--check");
    let at = (program.now)();
    let (mut checks, mut fixes, mut next) = (Vec::new(), Vec::new(), Vec::new());
    let (mut known, mut unread) = (Known::default(), Vec::new());
    for check in CHECKS {
        if named.is_some_and(|name| name != check.name) {
            continue;
        }
        let found = (check.looks)(program, &mut known).unwrap_or_else(|stop| {
            unread.push((check.name, (*stop.refusal).clone()));
            vec![Found::unread(check.name, *stop)]
        });
        let mut lines = Vec::new();
        for Found { line, fix } in found {
            fixes.extend(fix.filter(|fix| !fixes.contains(fix)));
            next.extend(line.next.clone());
            lines.push(line);
        }
        let name = check.name.to_owned();
        checks.push(DoctorCheck { name, lines });
    }
    let found = Doctor { at, checks };
    let args = DOCTOR.args(given);
    let Some(refusal) = refusal(&found, &unread) else {
        return Envelope::answered(&DOCTOR.line(), found, next).with_args(args);
    };
    if fixes.is_empty() {
        fixes.push(READ_THEM.to_owned());
    }
    next.extend(offered(&refusal, Some(DOCTOR.again(given))));
    Refused::of(refusal, &fixes.join(" ")).offering(&DOCTOR, args, next)
}

/// Returns the refusal that `found` is, with the whole of it as its details: `not_well` where a line says a fault; where none does, and the checks that `unread` names could read nothing, each refused as it holds, `away`, with the reason `unread`, where one of them may read it later, and else the refusal of the first, which the same line would meet again; none where neither is so.
fn refusal(found: &Doctor, unread: &[(&str, Refusal)]) -> Option<Refusal> {
    let faulty = |check: &&DoctorCheck| {
        let mut levels = check.lines.iter().map(|line| line.level);
        levels.any(|level| level == LineLevel::Fail)
    };
    let at_fault = found.checks.iter().filter(faulty);
    let at_fault = named(at_fault.map(|check| check.name.as_str()));
    let refusal = match (at_fault, unread) {
        (Some(at_fault), _) => {
            Refusal::new(Code::NotWell, &format!("A fault was found in {at_fault}."))
        }
        (None, []) => return None,
        (None, [(_, first), ..]) => {
            let names = named(unread.iter().map(|(name, _)| *name)).unwrap_or_default();
            let says = format!("No fault was found, and nothing could be read of {names}.");
            if unread.iter().any(|(_, refusal)| refusal.retryable()) {
                Refusal::new(Code::Away, &says).with_reason("unread")
            } else {
                first.clone().with_sentence(&says)
            }
        }
    };
    Some(refusal.with_shape(found))
}

/// Returns `names`, the names of checks, as a sentence lists them; none where there are none.
fn named<'a>(names: impl Iterator<Item = &'a str>) -> Option<String> {
    let names: Vec<String> = names.map(|name| format!("`{name}`")).collect();
    (!names.is_empty()).then(|| names.join(", "))
}
