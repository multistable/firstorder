// SPDX-License-Identifier: Apache-2.0
//! The judgements by which `policy check` checks a policy that read: what each context refuses in it, the board's and then landing's.

use cli::Judgements;
use wire::Problem;
use wire::policy::Policy;

/// The program's contexts, as they judge a policy.
pub(crate) struct Contexts;

impl Judgements for Contexts {
    fn judge(&self, policy: &Policy) -> Vec<Problem> {
        board_domain::policy::problems(policy)
            .into_iter()
            .chain(landing_domain::policy::problems(policy))
            .collect()
    }
}

#[cfg(test)]
mod tests;
