// SPDX-License-Identifier: Apache-2.0
//! Landing's rules, as pure functions: the cards that a pull is for; whose a pull is of one card, its own, its claim (of a pull request) or neither; what an open pull touches, of its files; what keeps an open pull from merging, of what the forge reports of it; what keeps the pulls of a card from being one change that may merge; the order in which a change's repositories land; the verdict on a change; the state of a pull that its card's log is owed; what came on a card's own pull since it was last told, and whether it wakes the card's agent; what landing refuses in a policy; what a repository's workflows would hand to an agent's branch; and what is told of what guards a repository.
//!
//! Nothing here reads a clock, the network, a file or randomness: a pull's text, its files as the forge lists them, the pulls as read or as found, what one card's log and the forge give of a pull, the state that the log's last line of a pull holds, what stands on a pull, what was told of it and who may write to its repository, the policy, the program's own login, the checks that the board gives, a repository's workflows, the rules of its default branch and the time come as values. Each rule is a law of `docs/spec/landing.md`.
//!
//! Beside the rules stand the values of a delivery (of the forge), its heading, its envelope and what it says, of which [`Said::pull`] names the pull; those of a forge token (of an installation), whose rights [`ForgeRights::of`] gives by the kind of a session; the account (of an installation), which says itself whether a person is its owner (of an account); and a repository as the forge is asked whether an installation covers it, which says itself whether one that the forge answers with is the one that was asked for, [`AskedRepository::is`].

mod account;
mod cards;
mod delivery;
mod flaws;
mod order;
mod owed;
pub mod policy;
mod pulls;
mod statuses;
mod touches;
mod verdict;
mod who_acts;
mod whose;
pub mod workflows;

/// What guards a repository: what the forge was read to say of its default branch and of its workflows, and what is told of that, line by line. Its files stand in `src/guards/`, and it has no file of its own, as `forge_token` has none.
pub mod guards {
    mod branch;
    mod files;
    mod rules;
    mod words;

    use wire::landing::{BranchName, GuardLine, RepositoryName};

    pub use rules::{
        BranchRule, Bypass, GuardsRead, LaterPush, OlderProtection, OwnersAsked, OwnersFile,
        PullRule, RuleAsks, RulesRead, TeamsAsked,
    };

    /// Returns what is told of what guards `repository`, which was read as `read`, where an agent's branch is `branch`: the lines of its default branch, and then those of its workflows, one of each at least. A line says that something is well only where the forge showed it, and nothing else is told of the same.
    #[must_use]
    pub fn guard_lines(
        repository: &RepositoryName,
        read: &GuardsRead,
        branch: &BranchName,
    ) -> Vec<GuardLine> {
        let of_branch = branch::told(read);
        let of_branch = of_branch
            .into_iter()
            .map(|told| told.line(repository, &read.branch));
        of_branch
            .chain(files::told(
                &read.workflows,
                repository,
                &read.commit,
                branch,
            ))
            .collect()
    }
}

/// A forge token (of an installation): its text and its end, the repositories that it opens, and its rights by the kind of a session. Its files stand in `src/forge_token/`, and it has no file of its own, since this folder holds as many files as a folder may.
mod forge_token {
    mod repositories;
    mod rights;
    mod token;

    pub use repositories::{NotRepositories, RepositoryId, TokenRepositories};
    pub use rights::{CardWrites, ForgeRights};
    pub use token::ForgeToken;
}

/// The account (of an installation), whether a person is its owner (of an account), and whether the installation covers a repository. Its files stand in `src/installation/`, and it has no file of its own, as `forge_token` has none.
mod installation {
    mod account;
    mod covered;
    mod owner;

    pub use account::{AccountId, AccountSort, Covers, InstallationAccount};
    pub use covered::{AskedRepository, CoveredRepository};
    pub use owner::{Membership, MembershipRole, MembershipState};
}

pub use cards::cards;
pub use delivery::{
    DeliveryId, Envelope, EnvironmentName, Heading, InstallationAct, InstallationId, PullAct,
    PushAct, PushedTo, ReviewAct, Said, ThreadAct,
};
pub use flaws::{Flaw, flaws};
pub use forge_token::{
    CardWrites, ForgeRights, ForgeToken, NotRepositories, RepositoryId, TokenRepositories,
};
pub use installation::{
    AccountId, AccountSort, AskedRepository, CoveredRepository, Covers, InstallationAccount,
    Membership, MembershipRole, MembershipState,
};
pub use order::Apply;
pub use owed::owed;
pub use pulls::{
    Came, Conflict, NamedTwice, News, OnPull, Pulls, Reviewed, Runs, Told, Word, WordKind,
    WordNumber, Wrote, came, unsure,
};
pub use statuses::{BEHIND_MOST, Status, statuses};
pub use touches::{
    Does, KNOWN_PATHS, KnownPath, PathPattern, TEST_LINES, TestLine, Touch, Touched, touches,
};
pub use verdict::{
    Change, Ended, Kept, Protected, SignOff, Unrequired, Verdict, WAITS_AT_MOST_SECONDS, verdict,
};
pub use who_acts::WhoActs;
pub use whose::{ClaimState, Footing, Linking, Pointer, Stray, Way, Whose, whose};
