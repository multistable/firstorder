// SPDX-License-Identifier: Apache-2.0
//! `cargo xtask resolution <commit>`: prints the resolution of a merge, what a hand or a tool made of it where it differs from git's own merge of its parents, which a reader reads where a record of an earlier commit no longer counts for the head. It asks git as `land` asks it to merge ([`super::git`]), so the two cannot differ.

use std::io::{self, Write};

use crate::finding::{Failure, Form};
use crate::members;

use super::git;

/// Prints the resolution of the merge `commit`, or a line that says that it has none, and returns the exit: 0 printed; 2 `commit` is no merge that the checkout holds, or git failed.
pub(crate) fn run(commit: &str, out: &mut impl Write, err: &mut impl Write) -> io::Result<u8> {
    let root = members::root()
        .map_err(|why| Failure::new("xtask", &why, "run it in a checkout of the repository"));
    match root.and_then(|root| git::resolution(&root, commit)) {
        Ok(Some(shown)) => writeln!(out, "{shown}").map(|()| 0),
        Ok(None) => writeln!(
            out,
            "resolution: `{commit}` is git's own merge of its parents, and its resolution is empty."
        )
        .map(|()| 0),
        Err(failure) => writeln!(err, "{}", failure.print(Form::Text)).map(|()| 2),
    }
}
