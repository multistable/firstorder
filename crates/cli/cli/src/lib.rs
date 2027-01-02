// SPDX-License-Identifier: Apache-2.0
//! The commands. Each line of words is answered with one line of JSON, the envelope of the published language, last, after any sayings, and with the status to exit with.
//!
//! The commands are those of [`COMMANDS`], each one entry of the list and one leaf's file. A line of no word, or of a group's words, is answered with the groups and commands that it holds, the lowest level first; another line that is not a command is answered too: the refusal says what to run instead. Under the feature `testing`, `testing` holds the values that stand in for the program's parts, each written once, and the program made of them, which the command line's own tests and its unit tests run the commands with.

mod answers;
/// The commands that read the asks: `ask list`, those that wait for the caller or on one card, and `ask show`, one of a card's; each a leaf's file in `src/asked/`. Those that put, answer and withdraw one write to its card, and are of the group `card`.
mod asked {
    pub(crate) mod list;
    pub(crate) mod show;
}
/// The command that makes an automation, whose leaf's file stands in `src/automation/`.
mod automation {
    pub(crate) mod create;
}
mod card;
mod cases;
mod commands;
mod database;
mod describe;
/// The command that reads the feed, whose leaf's file stands in `src/feed/`.
mod feed {
    pub(crate) mod page;
}
/// The commands of organisations: those which whoever runs the program runs on a database, the leaf's file of each of which stands in `src/org/`, but that of the one whose group is `automation`, with the part of the program that answers them all; and, in `src/org/state/`, the one by which a member reads how their own organisation stands, which the server answers.
mod org {
    pub(crate) mod create;
    pub(crate) mod invite;
    pub(crate) mod list;
    pub(crate) mod migrate;
    pub(crate) mod operate;
    pub(crate) mod state {
        pub(crate) mod show;
    }
}
mod permission;
mod policy;
/// The command that runs a pool's runner (of a pool), whose leaf's file stands in `src/pool/`.
mod pool {
    pub(crate) mod run;
}
mod read;
mod refused;
mod replay;
/// The commands that read the repositories, whose leaves' files stand in `src/repository/`: `repository list`, a page of them, and `repository get`, one.
mod repository {
    pub(crate) mod get;
    pub(crate) mod list;
}
mod serve;
/// The commands of a server that is up, beside `serve`: `up`, which brings one up and serves, `smoke`, which walks a card over one, and `doctor`, which asks one whether it is there and whom it takes its caller for; the leaf's file of each stands in `src/serving/`.
mod serving {
    pub(crate) mod doctor;
    pub(crate) mod smoke;
    pub(crate) mod up;
}
/// The commands of the skill that the program carries, a page that teaches an agent to work by it: `skill show` and `skill install`, each a leaf's file in `src/skill/`, where the page stands too, and what says which version of the program wrote one.
mod skill {
    mod carried;
    pub(crate) mod install;
    pub(crate) mod show;
}
#[cfg(feature = "testing")]
pub mod testing;
/// The commands of an organisation's tokens, whose leaves' files stand in `src/token/`: `token list`, a page of them, and `token end`, which ends one before its time.
mod token {
    pub(crate) mod end;
    pub(crate) mod list;
}
mod words;

pub use answers::{LOG_VARIABLE, Program, run, takes};
pub use automation::create::AUTOMATION_CREATE;
pub use card::Keys;
pub use cases::{Ruled, Rules};
pub use commands::{COMMANDS, Command, DEV_REPLAY, SERVE};
pub use database::{
    AddressRead, Addresses, DATABASE_VARIABLE, DatabaseGiven, DatabaseLogin, PASSWORD_VARIABLE,
};
pub use org::create::ORG_CREATE;
pub use org::invite::ORG_INVITE;
pub use org::list::ORG_LIST;
pub use org::migrate::MIGRATE;
pub use org::operate::{
    Asked, Automating, FirstToken, Granted, Inviting, KeptWith, Operate, Uncreated,
};
pub use policy::Judgements;
pub use pool::run::{POOL_RUN, RunPool, Running};
pub use read::guards::DevGuards;
pub use read::{DevRead, FORGE_TOKEN_VARIABLE};
pub use refused::Refused;
pub use replay::DevReplay;
pub use serve::{
    AppGiven, IssuerGiven, ListenFlag, MAKES_ORDER_SIGNING_KEY, MAKES_SIGNING_KEY,
    POOL_ISSUER_NAME, Part, Serve, Serving,
};
pub use serving::smoke::{Pace, Rested, Timer};
pub use serving::up::{Start, UP};
