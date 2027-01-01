// SPDX-License-Identifier: Apache-2.0
//! The issuers that a cell trusts to say which workload a program is, as a cluster's says it of each program that the cluster runs. Each is asked for its description and its keys, by the rules by which the issuer that people sign in at is, and for nothing else.

use std::collections::BTreeMap;
use std::sync::Arc;

use access_domain::sign_in;
use access_domain::workload::WorkloadClaims;
use access_ports::{Unvouched, WorkloadIssuers};
use http::Uri;
use tokio::time::Instant;

use super::reader::Reader;
use super::token::Token;
use super::{LONGEST, Unbuilt, description, within};

/// The issuers of workloads that whoever runs the cell names, each by its name, with the one reader of it. Only these are asked anything: a token of any other is refused with nobody asked, so that whoever makes a pool has the program ask no address. A clone is another handle on the same readers.
#[derive(Clone, Debug)]
pub struct ClusterIssuers(Arc<BTreeMap<sign_in::Issuer, Reader<Uri>>>);

impl ClusterIssuers {
    /// Returns the issuers that `named` names, one that it names twice among them once. None is asked anything yet.
    ///
    /// # Errors
    ///
    /// The case of [`Unbuilt`] that holds of the first that cannot be asked.
    pub fn new(named: impl IntoIterator<Item = sign_in::Issuer>) -> Result<Self, Unbuilt> {
        let readers = named
            .into_iter()
            .map(|name| Ok((name.clone(), Reader::new(name, description::keys)?)))
            .collect::<Result<_, _>>()?;
        Ok(Self(Arc::new(readers)))
    }
}

impl WorkloadIssuers for ClusterIssuers {
    async fn vouched(
        &self,
        issuer: &sign_in::Issuer,
        token: &str,
    ) -> Result<WorkloadClaims, Unvouched> {
        let token = Token::read(token)?;
        if !token.says(issuer)? {
            return Err(Unvouched::Elsewhere);
        }
        let reader = self.0.get(issuer).ok_or(Unvouched::Unnamed)?;
        within(Instant::now() + LONGEST, async {
            let keys = reader.description().await?;
            let said = reader.signed::<Unvouched>(&keys, &token).await?;
            Ok(said.workload()?)
        })
        .await
    }
}
