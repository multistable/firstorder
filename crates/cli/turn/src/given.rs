// SPDX-License-Identifier: Apache-2.0
//! What a launcher gave the program that runs an attempt: the files that it left, by the names that it gives them.

use std::fmt::Display;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use serde_json::Value;
use wire::Time;
use wire::flow::{AttemptToken, WorkOrder};

/// The file of the work order.
const ORDER: &str = "order";
/// The file of the attempt token.
pub(crate) const TOKEN: &str = "token";
/// The file that says when the attempt's claim was handed out. A launcher leaves none where the claim that it was handed does not say it, as that of a runner that checks its orders does not; nor does one of an older release.
const CLAIMED: &str = "claimed";
/// What the name of a token's file ends with while the token in it may not be whole.
const UNFINISHED: &str = "new";

/// What a scripted turn starts from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    /// The work order of its attempt.
    pub order: WorkOrder,
    /// The token that its attempt was claimed with.
    pub token: AttemptToken,
    /// When its attempt's claim was handed out, from which the minutes of the order's limits count. None where the launcher did not say.
    pub claimed: Option<Time>,
}

impl Given {
    /// Reads what the launcher left in `folder`.
    ///
    /// # Errors
    ///
    /// Returns which file is not there, or does not read, and why.
    pub(crate) fn read(folder: &Path) -> Result<Self, String> {
        let order = fs::read(folder.join(ORDER)).map_err(|error| unread(ORDER, &error))?;
        let token =
            fs::read_to_string(folder.join(TOKEN)).map_err(|error| unread(TOKEN, &error))?;
        let claimed = match fs::read_to_string(folder.join(CLAIMED)) {
            Ok(text) => {
                let read = serde_json::from_value(Value::String(text));
                Some(read.map_err(|error| unread(CLAIMED, &error))?)
            }
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(unread(CLAIMED, &error)),
        };
        Ok(Self {
            order: serde_json::from_slice(&order).map_err(|error| unread(ORDER, &error))?,
            token: token.try_into().map_err(|why| unread(TOKEN, &why))?,
            claimed,
        })
    }
}

/// Keeps `token`, an attempt token's text, in `file`, which its owner alone reads, in the place of the one that it may hold, in one step: a reader finds the older one or this one, whole.
///
/// # Errors
///
/// Returns why it could not be written: what stood there stands there still.
pub(crate) fn kept(file: &Path, token: &str) -> io::Result<()> {
    let beside = file.with_extension(UNFINISHED);
    // One that was cut short may stand there.
    let _ = fs::remove_file(&beside);
    let mut unfinished = File::options();
    unfinished.write(true).create_new(true).mode(0o600);
    unfinished.open(&beside)?.write_all(token.as_bytes())?;
    fs::rename(beside, file)
}

/// Returns the sentence that says that `file` was not read, for `why`.
fn unread(file: &str, why: &dyn Display) -> String {
    format!(
        "The file `{file}` could not be read: {why}. A pool's launcher starts a scripted turn, in a folder where it leaves the files of one attempt."
    )
}
