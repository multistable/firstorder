// SPDX-License-Identifier: Apache-2.0
//! The judgements by which `policy check` checks a policy that read: what each context refuses in it. The board is the one context that judges a policy today.

use cli::Judgements;
use wire::policy::{Policy, Problem};

/// The program's contexts, as they judge a policy.
pub(crate) struct Contexts;

impl Judgements for Contexts {
    fn judge(&self, policy: &Policy) -> Vec<Problem> {
        board_domain::policy::problems(policy)
    }
}
