// SPDX-License-Identifier: Apache-2.0
//! The address that a part of the server listens at: that it is taken, why it could not be, and the line that says where the server is reached.

use std::io::{self, ErrorKind};
use std::net::SocketAddr;

use cli::{ListenFlag, Refused};
use serde_json::Value;
use tokio::net::TcpListener;
use wire::{Code, Saying};

/// Listens on `listen`, and returns the socket with the address that it listens on, as a line says it: `listen`, or the port that the system chose where that is `0`. `flag` is the one that gave it.
///
/// # Errors
///
/// What [`unbound`] says; and `bug` where the system does not say where the socket listens.
pub(super) async fn bound(
    listen: SocketAddr,
    flag: ListenFlag,
) -> Result<(TcpListener, String), Box<Refused>> {
    let socket = TcpListener::bind(listen)
        .await
        .map_err(|error| unbound(&error, flag, listen))?;
    let listened = socket.local_addr().map_err(|error| {
        Refused::bug(&format!("The address listened on is not known: {error}."))
    })?;
    Ok((socket, listened.to_string()))
}

/// Returns `serve`'s line that says that it listens on `listened`, which names nobody.
pub(super) fn listening(listened: &str) -> Saying {
    Saying::Listening {
        address: listened.to_owned(),
        whom: None,
    }
}

/// Says to `saying` the line `line`, which says where the server is reached: where it listens, or where its person signs in.
///
/// # Errors
///
/// `bug` where it did not go out: the server then ends before it serves, since nobody would know where.
pub(super) fn listens(
    line: &Saying,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Result<(), Box<Refused>> {
    if saying(line) {
        return Ok(());
    }
    Err(Refused::bug(
        "A line that says where the server is reached did not go out, so it does not serve.",
    ))
}

/// Reads why `listen`, the address that `flag` gives, could not be listened on: held already, `address_taken`, by another program, or by this one, whose line may give two addresses that are spelled apart and that the system takes for one; for any other reason, `usage`, with the system's words, since the address is what is wrong. The fix says how the address is written as the flag's own reader takes it.
fn unbound(error: &io::Error, flag: ListenFlag, listen: SocketAddr) -> Box<Refused> {
    let ListenFlag { name, written } = flag;
    let unbound = if error.kind() == ErrorKind::AddrInUse {
        Refused::new(
            Code::AddressTaken,
            &format!(
                "The address that `{name}` gives, `{listen}`, is held already: by another program, or by this one, where the two addresses that its line gives are one to the system."
            ),
            &format!(
                "Give `{name}` an address that nothing holds, written `{written}`, or stop the program that holds this one."
            ),
        )
    } else {
        Refused::usage(
            &format!("The address `{listen}` cannot be listened on: {error}."),
            &format!(
                "Give `{name}` an address of this machine, written `{written}`, with a port that its user may take."
            ),
        )
    };
    let key = name.trim_start_matches('-');
    unbound.told([(key, Value::from(listen.to_string()))])
}
