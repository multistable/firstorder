// SPDX-License-Identifier: Apache-2.0
//! The issuers of workloads, as a port: what a caller asks of those that a cell trusts to say which workload a program is. They are the ones that whoever runs the cell names, and an adapter holds them all; none of them signs a person in, which [`Issuer`](crate::Issuer) does.

use access_domain::sign_in::Issuer;
use access_domain::workload::WorkloadClaims;

use crate::{Away, Untrusted};

/// The issuers that a cell trusts to say which workload a program is, as whoever is called by one asks them.
pub trait WorkloadIssuers: Send + Sync {
    /// Returns what the identity token `token` says, which `issuer` is to have signed.
    ///
    /// The token is that issuer's: it says so itself, and a key that the issuer publishes signed it, by that key's own method. That is all that an answer means: whether the token is of the workload that is expected, for its audience and within its time is judged by [`judge_workload`](access_domain::workload::judge_workload) alone. So whoever calls this hands what it answers on to be judged, and reads no claim before.
    ///
    /// # Errors
    ///
    /// The case of [`Unvouched`] that holds, of which the first two are told before anybody is asked.
    fn vouched(
        &self,
        issuer: &Issuer,
        token: &str,
    ) -> impl Future<Output = Result<WorkloadClaims, Unvouched>> + Send;
}

/// Why nothing that a workload's identity token says is taken. No case holds a value of the token or of the issuer's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unvouched {
    /// The token says that another issuer gave it than the one that was to have signed it, so nobody was asked.
    Elsewhere,
    /// The cell names no such issuer, so nobody was asked. It stays so until whoever runs the cell names it.
    Unnamed,
    /// The issuer is away, which says nothing of the workload.
    Away(Away),
    /// The token is not believed.
    Untrusted(Untrusted),
}

impl From<Away> for Unvouched {
    fn from(away: Away) -> Self {
        Self::Away(away)
    }
}

impl From<Untrusted> for Unvouched {
    fn from(untrusted: Untrusted) -> Self {
        Self::Untrusted(untrusted)
    }
}
