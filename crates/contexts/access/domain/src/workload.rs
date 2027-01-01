// SPDX-License-Identifier: Apache-2.0
//! What a workload's identity token claims, and whether it is the token of the one workload that is expected: of its subject, for its audience alone, within its time, and for an hour at the most.
//!
//! Whose token it is, and whether that issuer signed it, are judged before, by whatever read it into [`WorkloadClaims`], and are not judged here. It says nothing of a person, so nothing here signs anybody in: what a person's token claims is judged by [`sign_in::judge`](crate::sign_in::judge).

use std::collections::BTreeSet;

use wire::Time;

use crate::sign_in::{AHEAD, Issuer, Subject};
use crate::token::OPENING;

/// The longest that a workload's identity token lasts, in seconds, from when it was issued to when it ends: an hour, which is what a cluster gives a program that asks for no other.
const LONGEST: u32 = 3_600;

/// What is expected of a workload: whose token it shows, and what that token says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workload {
    /// The issuer that knows it.
    pub issuer: Issuer,
    /// That issuer's own id for it.
    pub subject: Subject,
    /// The one audience that its token is to be for.
    pub audience: String,
}

/// The claims of a workload's identity token whose signature is checked, each read once from the token into its type. Their `Debug` leaves the subject out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkloadClaims {
    /// Which workload it is said of, as its issuer knows it.
    pub subject: Subject,
    /// Its audiences: whom it is for.
    pub audiences: BTreeSet<String>,
    /// When it begins, where it says so: before this instant it is not taken.
    pub begins: Option<Time>,
    /// When it was issued.
    pub issued: Time,
    /// When it ends: from this instant on it is not taken.
    pub ends: Time,
}

/// Why the claims of a workload's identity token are refused, in the order in which they are judged. No case holds a value that the token gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotTheWorkload {
    /// It is of another subject.
    Subject,
    /// It was not made for the workload's audience alone.
    Audience,
    /// It has ended.
    Ended,
    /// It was issued more than 60 seconds ahead of the program's time.
    Ahead,
    /// It begins more than 60 seconds ahead of the program's time.
    Early,
    /// It lasts longer than an hour.
    Lasting,
}

/// Judges whether `claims` are those of `workload`, at `at`.
///
/// # Errors
///
/// The first case of [`NotTheWorkload`] that holds.
pub fn judge_workload(
    claims: &WorkloadClaims,
    workload: &Workload,
    at: Time,
) -> Result<(), NotTheWorkload> {
    if claims.subject != workload.subject {
        return Err(NotTheWorkload::Subject);
    }
    if claims.audiences.len() != 1 || !claims.audiences.contains(&workload.audience) {
        return Err(NotTheWorkload::Audience);
    }
    if at >= claims.ends {
        return Err(NotTheWorkload::Ended);
    }
    let latest = at.plus_seconds(AHEAD);
    if claims.issued > latest {
        return Err(NotTheWorkload::Ahead);
    }
    if claims.begins.is_some_and(|begins| begins > latest) {
        return Err(NotTheWorkload::Early);
    }
    if claims.ends > claims.issued.plus_seconds(LONGEST) {
        return Err(NotTheWorkload::Lasting);
    }
    Ok(())
}

/// Returns whether `text` has the form of a token that an issuer signs: three parts that a `.` parts, the first of which does not open as each token of ours does, since no issuer's can. What has it not is asked of no issuer, and of no store.
#[must_use]
pub fn has_signed_form(text: &str) -> bool {
    !text.starts_with(OPENING) && text.split('.').count() == 3
}
