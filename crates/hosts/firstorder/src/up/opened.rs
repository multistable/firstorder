// SPDX-License-Identifier: Apache-2.0
//! How the person who runs `up` is signed in from a browser of their own machine, with no issuer: as it begins to serve, `up` makes an opening for them, and says the address that holds its code. This is the one place that makes an opening, and the one that decides whether there is one: only where a terminal reads what the program says, since whoever reads the address can sign in as them. A pipe or a file is told nothing, so an agent that runs `up` by one is given nothing to sign in by. An agent that gives it a terminal of its own making is taken for the person who runs it, since the program cannot tell the two apart.

use std::io::IsTerminal;
use std::net::SocketAddr;
use std::slice;

use access_api::{Opens, PAGE};
use access_application::{Email, Once, OpeningCode, Store as _, opening};
use board_application::Store as _;
use cli::{Asked, Refused};
use firstorder_http::PublicAddress;
use pg::{Address, Bound};
use wire::{OpenAt, Saying};

use crate::machine::random;
use crate::refusals::{unkept, unstored};

#[cfg(test)]
pub(super) mod tests;

/// What reads the lines that the program says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Output {
    /// A terminal, whose reader is taken for the person who runs the program.
    Terminal,
    /// Anything else, as a file, or the pipe by which another program reads them.
    Elsewhere,
}

impl Output {
    /// Returns what reads `output`, the program's standard output.
    pub(crate) fn of(output: &impl IsTerminal) -> Self {
        if output.is_terminal() {
            Self::Terminal
        } else {
            Self::Elsewhere
        }
    }
}

/// How the browsers of its machine are signed in at an `up` that listens on a loopback address. [`opened`] alone makes one, so that no other program that serves holds an opening.
pub(crate) struct Opened(Opens);

impl Opened {
    /// Returns the address at which those browsers reach the program, with the cookie of a sign-in there.
    pub(crate) const fn public(&self) -> &PublicAddress {
        &self.0.public
    }

    /// Returns what the addresses of signing in answer by.
    pub(crate) fn into_opens(self) -> Opens {
        self.0
    }
}

/// Returns how browsers are signed in at the `up` that listens at `listened`, on `bound`, its organisation's database, which `address` names, for `command`; and, where `output` is a terminal, the line that says the address at which the person whom `asked` names, a member of its organisation by then, signs in once. Where it is not, no code is drawn: nobody is signed in there anew, a browser that signed in at an earlier `up` on the same port still is, and it can sign out.
///
/// # Errors
///
/// `bug` where `listened` is no loopback address, before anything is drawn, and where the system gives no random bytes; and `busy`, `away` or `bug` where the store does not answer.
pub(super) async fn opened(
    bound: Bound,
    asked: &Asked,
    listened: SocketAddr,
    output: Output,
    address: &Address,
    command: &str,
) -> Result<(Opened, Option<Saying>), Box<Refused>> {
    let public = PublicAddress::of_this_machine(listened).ok_or_else(|| {
        Refused::bug("`up` listens at an address that another machine may reach, where it signs nobody in by a code that it says.")
    })?;
    let (once, saying) = match output {
        Output::Elsewhere => (None, None),
        Output::Terminal => {
            let (once, code) = made(bound, asked, address, command).await?;
            let at = format!("{PAGE}?org={}#{}", asked.id, code.written());
            let saying = Saying::Opens(OpenAt {
                address: public.of(&at),
                ends: once.ends(),
            });
            (Some(once), Some(saying))
        }
    };
    Ok((Opened(Opens { public, once }), saying))
}

/// Makes the opening of the person whom `asked` names, by the time of `bound`, and returns it with its code.
///
/// # Errors
///
/// As [`opened`] says of the system's random bytes and of the store.
async fn made(
    bound: Bound,
    asked: &Asked,
    address: &Address,
    command: &str,
) -> Result<(Once, OpeningCode), Box<Refused>> {
    let doing = "The opening of the pages";
    let unread = |failure| unkept(failure, address, doing, command);
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let board = board_infrastructure::PostgresStore::new(bound);
    let person = Email::read(&asked.admin);
    let actors = access
        .actors(slice::from_ref(&person))
        .await
        .map_err(unread)?;
    let member = actors.get(&person).copied().ok_or_else(|| {
        Refused::bug("The person who runs `up` is no member of the organisation that it serves.")
    })?;
    let random = random()?;
    let unit = board
        .begin()
        .await
        .map_err(|failure| unstored(failure, address, doing, command))?;
    opening(&access, unit, asked.id.clone(), member, &random)
        .await
        .map_err(unread)
}
