// SPDX-License-Identifier: Apache-2.0
//! `cargo xtask remainder <read> <head>`: prints the remainder of the commit `<head>` beside the commit `<read>`, what a reader of the read commit has not read of the head. That is the message of each commit that the head holds and that neither the read commit nor the commit of `main` that the head holds holds; and how the head's tree differs from git's own merge of the read commit with that commit of `main`, which holds everything that came from neither by that merge, whatever made it: a conflict's resolution, a change that a merge carries, a branch that `main` does not hold, a commit of the author's. It merges as `land` judges ([`super::git`]), so where the tree does not differ and the merge is clean, a record of `<read>` counts for a head that holds `main`'s tip.

use std::io::{self, Write};

use crate::finding::{Failure, Form};
use crate::members;

use super::git;

/// Prints the remainder of `head` beside `read`, and returns the exit: 0 printed; 2 an id names no commit, or git failed.
pub(crate) fn run(
    read: &str,
    head: &str,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    let root = members::root()
        .map_err(|why| Failure::new("xtask", &why, "run it in a checkout of the repository"));
    let remainder = match root.and_then(|root| git::remainder(&root, read, head)) {
        Ok(remainder) => remainder,
        Err(failure) => return writeln!(err, "{}", failure.print(Form::Text)).map(|()| 2),
    };
    let merged = &remainder.merged;
    writeln!(
        out,
        "remainder: of `{head}`, beside git's own merge of `{read}` with `{}`, the commit of `main` that it holds.",
        remainder.main
    )?;
    if remainder.commits.is_empty() {
        writeln!(
            out,
            "remainder: the head holds no commit that neither the read commit nor that commit of `main` holds."
        )?;
    } else {
        writeln!(
            out,
            "remainder: each commit that the head holds, and that neither the read commit nor that commit of `main` holds, with its message:"
        )?;
        write!(out, "{}", remainder.commits)?;
    }
    for file in &merged.conflicted {
        writeln!(out, "remainder: conflicted: {file}")?;
    }
    if !merged.clean && merged.conflicted.is_empty() {
        writeln!(
            out,
            "remainder: git's own merge conflicts, and names no file; its lines on the conflict follow."
        )?;
    }
    for line in &merged.conflicts {
        writeln!(out, "{line}")?;
    }
    if merged.clean && remainder.shown.is_empty() {
        writeln!(
            out,
            "remainder: no difference. The tree of `{head}` is git's own merge of the two, with no conflict, and a record of `{read}` counts for it once it holds `main`'s tip."
        )?;
    }
    write!(out, "{}", remainder.shown).map(|()| 0)
}
