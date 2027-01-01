// SPDX-License-Identifier: Apache-2.0
//! The check `server` of `doctor`: whether the server answers, whether it reaches its database, and which version it is beside this program's.

use client::{Client, LATE, NO_CONNECTION, Ready, Server, local};
use wire::{LineLevel, NextAction, Refusal};

use super::{Check, Found, Known, Looked};
use crate::answers::Program;
use crate::serving::up::UP;

/// The server, by what `/readyz` answers.
pub(super) const SERVER: Check = Check {
    name: "server",
    looks,
};

/// Asks the server whether it is ready, and returns what was found of it, and keeps in `known` whether it lacks its database. That nothing took the call is a fault, and another that no answer came in time; what answers and does not answer as the server does, and a connection that ended, leave the server unread.
fn looks(program: &Program<'_>, known: &mut Known) -> Looked {
    let server = program.transport.server()?;
    let at = server.url();
    let found = match Client::new(program.transport).ready() {
        Ok(Ready::Yes(build)) => {
            let says = format!(
                "The server at `{at}` answers, and reaches its database. It is `{}`, build `{}`; this program is `{}`.",
                build.version, build.build, program.version
            );
            Found::at(LineLevel::Ok, at, says)
        }
        Ok(Ready::No(_)) => {
            known.no_database = true;
            let says = format!(
                "The server at `{at}` answers, and does not reach its database. Whoever runs it has to look."
            );
            let fix = "Ask whoever runs the server to look at its database.".to_owned();
            Found::at(LineLevel::Fail, at, says).mended(Some(fix), None)
        }
        Ok(Ready::Another(stop)) => return Err(stop),
        Err(stop) => match stop.refusal.reason() {
            Some(NO_CONNECTION) => silent(at),
            Some(LATE) => late(server, &stop.refusal),
            Some(_) | None => return Err(stop),
        },
    };
    Ok(vec![found])
}

/// Returns what was found where `server` was called and no answer came in time, in the words of `refusal`, the client's: a fault, which no command mends, since something may be there, so that whoever runs the server has to look.
fn late(server: &Server, refusal: &Refusal) -> Found {
    let fix = format!(
        "Ask whoever runs the server why it does not answer, and whether the address that {} holds is still its own.",
        server.whence()
    );
    Found::at(LineLevel::Fail, server.url(), refusal.to_string()).mended(Some(fix), None)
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
