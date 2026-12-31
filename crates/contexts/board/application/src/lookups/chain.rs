// SPDX-License-Identifier: Apache-2.0
//! The first line where the chain of an organisation's log is broken, found by reading the whole log a run at a time.

use std::collections::BTreeSet;
use std::num::NonZeroU16;

use board_domain::chain::{Broken, Tip, verify_head};
use board_ports::{Failure, Followed, Store};

/// Reads the whole log of the organisation that `store` is bound to, `run` lines at a time and outside any unit, holds each line to the chain from the tip of the run before it, as the domain's `verify` does, and then holds the log's head to the last line, as [`verify_head`] does. Returns the first line where the chain is broken, and how; none where it holds.
///
/// The head is read together with the lines after the last one judged, in one snapshot, and is held to the last only where there are none: the lines that were written meanwhile are judged first, so that a log that is written to while it is read is not taken for broken. No line says of another that it was redacted, so each line is held to its own digest.
///
/// # Errors
///
/// The store's failure, as `Store::chained` and `Store::follow` say: `Failure::Corrupt` where a row's number is no line's among them.
pub async fn first_broken<S: Store>(store: &S, run: NonZeroU16) -> Result<Option<Broken>, Failure> {
    let none = BTreeSet::new();
    let mut tip: Option<Tip> = None;
    loop {
        let read = store.chained(tip.as_ref().map(|tip| tip.seq), run).await?;
        tip = match read.verify(tip, &none) {
            Ok(whole) => whole.tip,
            Err(broken) => return Ok(Some(broken)),
        };
        if read.lines.len() < usize::from(run.get()) {
            let after = tip.as_ref().map(|tip| tip.seq);
            let Followed { lines, head } = store.follow(after, NonZeroU16::MIN).await?;
            if lines.is_empty() {
                return Ok(verify_head(tip.as_ref(), head));
            }
        }
    }
}
