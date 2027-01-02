// SPDX-License-Identifier: Apache-2.0
//! A turn as the client calls for it: where the token of its attempt is found, and which turn that token is of, read from its own text, so that a command that the turn sends goes to that turn's own address, and nothing else that its caller gives says so. No argument gives a token, since a machine's list of what runs shows each argument.

use std::ffi::OsString;

use wire::flow::AttemptRef;
use wire::{AttemptText, Code};

use crate::call::Stop;
use crate::credentials::{Held, Server, URL_VARIABLE, addressed, judged};
use crate::source::Source;

/// The variable of the program's environment that names the file that holds the token of a turn's attempt, as what runs the turn writes it there and keeps it renewed: the launcher over a cluster sets it for each session. The token goes only with the address of [`URL_VARIABLE`].
pub const TOKEN_FILE_VARIABLE: &str = "FIRSTORDER_TOKEN_FILE";

impl Server {
    /// Returns the attempt that the token is of, where it is an attempt's, as its text says it: its card and its turn are those whose endpoints it opens. It judges nothing: whether the program signed it, and whether it has ended, are the server's to say.
    pub(crate) fn attempt(&self) -> Option<AttemptRef> {
        let (text, _) = AttemptText::read(self.token())?;
        serde_json::from_slice(&text.says).ok()
    }
}

/// Returns the server that a turn calls, and the token of its attempt that it calls with: from `url`, the value of [`URL_VARIABLE`], and from the file at `path`, which [`TOKEN_FILE_VARIABLE`] names and which the host read as `token` says: its text, or why it was not read. No other token stands in for one that is missing here, so that what a turn sends is never sent as somebody else's.
///
/// # Errors
///
/// `not_signed_in` where `url` is not set, or the file was not read; `usage` where the address is not one, or the token is none that a header can carry, or no attempt's. Each names its variable, and none holds anything of the file's text.
pub fn found_for_a_turn(
    url: Option<OsString>,
    path: &str,
    token: Result<String, String>,
) -> Result<Server, Box<Stop>> {
    let whence = format!("the file `{path}`, which `{TOKEN_FILE_VARIABLE}` names,");
    let fix = format!(
        "Set `{TOKEN_FILE_VARIABLE}` to the file that what runs the turn keeps its attempt's token in; or unset it, where no turn runs this command."
    );
    let url = url.filter(|url| !url.is_empty()).ok_or_else(|| {
        Stop::new(
            Code::NotSignedIn,
            &format!(
                "`{TOKEN_FILE_VARIABLE}` is set and `{URL_VARIABLE}` is not, and an attempt's token goes to no address but the one that is given with it."
            ),
            &addressed(&format!("`{URL_VARIABLE}`")),
        )
    })?;
    let token = token.map_err(|why| {
        Stop::new(
            Code::NotSignedIn,
            &format!("The token that {whence} is to hold is not read: {why}"),
            &fix,
        )
    });
    // An address that is no UTF-8 text is no address, as an empty one is none.
    let url = url.into_string().unwrap_or_default();
    let server = judged(
        Held {
            value: &url,
            whence: &format!("`{URL_VARIABLE}`"),
            fix: &addressed(&format!("`{URL_VARIABLE}`")),
        },
        Held {
            value: token,
            whence: &whence,
            fix: &fix,
        },
        Source::Variables,
    )?;
    if server.attempt().is_none() {
        let says = format!(
            "The token that {whence} holds is no attempt's, and a turn calls by its attempt's alone."
        );
        return Err(Box::new(Stop::new(Code::Usage, &says, &fix)));
    }
    Ok(server)
}
