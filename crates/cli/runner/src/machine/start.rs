// SPDX-License-Identifier: Apache-2.0
//! What a launcher and the supervisor of an attempt share of how each starts a program and collects it: the launcher starts the supervisor, and the supervisor the attempt's program.
//!
//! **Each starts its program by `posix_spawn`, which starts the file that it is given, or nothing.** The standard library's `Command` starts one through a call that, on macOS, hands a file of a form that the machine does not know to a shell, which reads it as a script. Nor does it let a caller say which signals the program begins with at their default, and a program inherits each one that is ignored where it was started.

use std::ffi::{CString, OsStr};
use std::io;
use std::os::unix::ffi::OsStrExt as _;

use nix::errno::Errno;
use nix::sys::wait::{WaitStatus, waitpid};
use nix::unistd::Pid;

/// Returns `words`, the name that a program is started under and its arguments, as the call takes them.
///
/// # Errors
///
/// Returns that one of them holds a zero byte, which no program can be given.
pub(super) fn words<'a>(words: impl IntoIterator<Item = &'a OsStr>) -> io::Result<Vec<CString>> {
    let words = words.into_iter().map(|word| CString::new(word.as_bytes()));
    Ok(words.collect::<Result<_, _>>()?)
}

/// Returns `variables`, each a name and a value, as the call takes a program's environment.
///
/// # Errors
///
/// Returns that one of them holds a zero byte, which no program can be given.
pub(super) fn environment<T: AsRef<OsStr>>(
    variables: impl IntoIterator<Item = (T, T)>,
) -> io::Result<Vec<CString>> {
    let variables = variables.into_iter().map(|(name, value)| {
        let variable = [name.as_ref().as_bytes(), b"=", value.as_ref().as_bytes()];
        CString::new(variable.concat())
    });
    Ok(variables.collect::<Result<_, _>>()?)
}

/// Waits until `child` ended, collects it, and returns how it ended.
///
/// # Errors
///
/// Returns why the machine does not say it.
pub(super) fn collect(child: Pid) -> nix::Result<WaitStatus> {
    loop {
        match waitpid(child, None) {
            Err(Errno::EINTR) => {}
            status => return status,
        }
    }
}
