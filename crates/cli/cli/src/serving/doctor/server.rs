// SPDX-License-Identifier: Apache-2.0
//! The check `server` of `doctor`: whether the server answers, whether it reaches its database, and which version it is beside this program's.

use client::{Client, Ready, Stop, local};
use wire::{Code, LineLevel, NextAction, Open};

use super::{Check, Found};
use crate::answers::Program;
use crate::serving::up::UP;

/// The server, by what `/readyz` answers.
pub(super) const SERVER: Check = Check {
    name: "server",
    looks,
};

/// Asks the server whether it is ready, and returns what was found of it. That nothing answers is a fault; what answers and does not answer as the server does leaves the server unread.
fn looks(program: &Program<'_>) -> Result<Vec<Found>, Box<Stop>> {
    let at = program.transport.server()?;
    let found = match Client::new(program.transport).ready() {
        Ok(Ready::Yes(build)) => {
            let says = format!(
                "The server at `{at}` answers, and reaches its database. It is `{}`, build `{}`; this program is `{}`.",
                build.version, build.build, program.version
            );
            Found::at(LineLevel::Ok, at, says)
        }
        Ok(Ready::No(_)) => {
            let says = format!(
                "The server at `{at}` answers, and does not reach its database. Whoever runs it has to look."
            );
            let fix = "Ask whoever runs the server to look at its database.".to_owned();
            Found::at(LineLevel::Fail, at, says).mended(Some(fix), None)
        }
        Err(stop) if stop.refusal.code() == Open::Known(Code::Away) => silent(at),
        Ok(Ready::Another(stop)) | Err(stop) => return Err(stop),
    };
    Ok(vec![found])
}

/// Returns what was found where nothing answers at `at`, the server's address: a fault, which `up` mends where the address is this machine's, and else whoever runs the server.
fn silent(at: &str) -> Found {
    let (fix, next) = if local(at) {
        (
            "Run `firstorder up` in a git repository on this machine, and leave it running.",
            Some(NextAction::literal(&UP.line(), UP.says)),
        )
    } else {
        (
            "Ask whoever runs the server whether it is up, and whether that is still its address.",
            None,
        )
    };
    let says = format!("Nothing answers at `{at}`.");
    Found::at(LineLevel::Fail, at, says).mended(Some(fix.to_owned()), next)
}
