// SPDX-License-Identifier: Apache-2.0
//! Whether whoever calls is the workload that is expected: its issuer is asked, and what the token says is judged by the time that the caller hands in. Nothing is kept of it, and no line is written here: whoever is called writes the one line of a refusal, by the word that [`NotWorkload::word`] gives it.

use access_domain::workload::{NotTheWorkload, Workload, judge_workload};
use access_ports::{Unvouched, WorkloadIssuers};
use wire::Time;

/// Why whoever calls is not the workload that is expected, or is not known to be. No case holds a value of what they showed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotWorkload {
    /// The workload's issuer does not vouch for the token, or was not asked, or is away.
    Unvouched(Unvouched),
    /// The token is the issuer's, and is not this workload's, or not now.
    Claims(NotTheWorkload),
}

impl From<Unvouched> for NotWorkload {
    fn from(why: Unvouched) -> Self {
        Self::Unvouched(why)
    }
}

impl From<NotTheWorkload> for NotWorkload {
    fn from(why: NotTheWorkload) -> Self {
        Self::Claims(why)
    }
}

impl NotWorkload {
    /// Returns its word, which a log line says and no caller is told.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Unvouched(Unvouched::Elsewhere) => "token_issuer",
            Self::Unvouched(Unvouched::Unnamed) => "issuer_not_named",
            Self::Unvouched(Unvouched::Away(away)) => away.word(),
            Self::Unvouched(Unvouched::Untrusted(why)) => why.word(),
            Self::Claims(NotTheWorkload::Subject) => "token_subject",
            Self::Claims(NotTheWorkload::Audience) => "token_audience",
            Self::Claims(NotTheWorkload::Ended) => "token_ended",
            Self::Claims(NotTheWorkload::Ahead) => "token_ahead",
            Self::Claims(NotTheWorkload::Early) => "token_early",
            Self::Claims(NotTheWorkload::Lasting) => "token_lasting",
        }
    }
}

/// Holds whoever shows `shown` to be `workload`, at `at`: `issuers` say whether its issuer signed that, and what it says is then judged.
///
/// # Errors
///
/// The case of [`NotWorkload`] that holds.
pub async fn is_workload<I: WorkloadIssuers>(
    issuers: &I,
    shown: &str,
    workload: &Workload,
    at: Time,
) -> Result<(), NotWorkload> {
    let claims = issuers.vouched(&workload.issuer, shown).await?;
    Ok(judge_workload(&claims, workload, at)?)
}
