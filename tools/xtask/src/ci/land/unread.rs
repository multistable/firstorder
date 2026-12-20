// SPDX-License-Identifier: Apache-2.0
//! `cargo xtask unread <read> <head>`: prints what a reader of the commit `<read>` has not read of the commit `<head>`: how the head's tree differs from git's own merge of the read commit with the commit of `main` that the head holds. That is everything that came neither from the read commit nor from `main` by git's own merge: a conflict's resolution, a change that a merge carries, a branch that `main` does not hold, a commit of the author's. It merges as `land` judges ([`super::git`]), so where it prints nothing, a record of `<read>` counts for a head that holds `main`'s tip.

use std::io::{self, Write};

use crate::finding::{Failure, Form};
use crate::members;

use super::git;

/// Prints what a read of `read` left unread of `head`, or a line that says that it left nothing, and returns the exit: 0 printed; 2 an id names no commit, or git failed.
pub(crate) fn run(
    read: &str,
    head: &str,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    let root = members::root()
        .map_err(|why| Failure::new("xtask", &why, "run it in a checkout of the repository"));
    let unread = match root.and_then(|root| git::unread(&root, read, head)) {
        Ok(unread) => unread,
        Err(failure) => return writeln!(err, "{}", failure.print(Form::Text)).map(|()| 2),
    };
    writeln!(
        out,
        "unread: of `{head}`, beside git's own merge of `{read}` with `{}`, the commit of `main` that it holds.",
        unread.main
    )?;
    for file in &unread.conflicted {
        writeln!(out, "conflicted: {file}")?;
    }
    if unread.conflicted.is_empty() && unread.shown.is_empty() {
        writeln!(
            out,
            "unread: nothing. The tree of `{head}` is git's own merge of the two, and a record of `{read}` counts for it once it holds `main`'s tip."
        )?;
    }
    write!(out, "{}", unread.shown).map(|()| 0)
}
