// SPDX-License-Identifier: Apache-2.0
//! Landing's rules against the laws of `docs/spec/landing.md`: the cards that a pull is for, what an open pull touches, what keeps an open pull from merging, the flaws of a change, the order of its repositories, the verdict on it, the state of a pull that its card's log is owed, what came on a card's own pull since it was last told, what landing refuses in a policy, what a repository's workflows would hand to an agent's branch, what is told of what guards a repository, the names of a delivery (of the forge), a forge token (of an installation) with its rights, and who owns the account (of an installation).

#[cfg(test)]
mod cards;
#[cfg(test)]
mod delivery;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod flaws;
#[cfg(test)]
mod forge_token;
#[cfg(test)]
mod guards {
    mod branch;
    mod files;
}
#[cfg(test)]
mod installation {
    mod owner;
}
#[cfg(test)]
mod order;
#[cfg(test)]
mod owed;
#[cfg(test)]
mod policy;
#[cfg(test)]
mod pulls;
#[cfg(test)]
mod statuses;
#[cfg(test)]
mod touches;
#[cfg(test)]
mod verdict;
#[cfg(test)]
mod whose;
#[cfg(test)]
mod workflows;
