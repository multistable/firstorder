// SPDX-License-Identifier: Apache-2.0
//! The commands, as a caller meets them.

/// The commands that read the asks that wait, whose leaves' files stand in `src/asked/`.
#[cfg(test)]
mod asked {
    mod list;
    mod show;
}
#[cfg(test)]
mod cards;
#[cfg(test)]
mod cases;
#[cfg(test)]
mod census;
/// How a command opens its database, which `src/database.rs` reads of its line.
#[cfg(test)]
mod database {
    mod login;
}
/// The command that asks whether the server is there and whom it takes its caller for, by what each of its checks finds and by what they find together; its leaf's file stands in `src/serving/`.
#[cfg(test)]
mod doctor {
    mod asked;
    mod credential;
    mod server;
    mod together;
    mod turns;
}
/// The command that reads the feed, whose leaf's file stands in `src/feed/`.
#[cfg(test)]
mod feed {
    mod page;
}
#[cfg(test)]
mod help;
#[cfg(test)]
mod org;
#[cfg(test)]
mod org_create;
#[cfg(test)]
mod permission;
#[cfg(test)]
mod policy;
/// The command that runs a pool's runner (of a pool), whose leaf's file stands in `src/pool/`, and the lines that the pool's chart passes it.
#[cfg(test)]
mod pool {
    mod charted;
    mod run;
}
#[cfg(test)]
mod read;
#[cfg(test)]
mod refused;
#[cfg(test)]
mod replay;
/// The commands that read the repositories, whose leaves' files stand in `src/repository/`.
#[cfg(test)]
mod repository {
    mod get;
    mod list;
}
#[cfg(test)]
mod serve;
/// The skill that the program carries: its page, held to the program that it teaches, and `skill show`. What `skill install` writes is held by the built program's tests, which may read the disk.
#[cfg(test)]
mod skill {
    mod page;
    mod show;
}
#[cfg(test)]
mod smoke;
/// The commands of an organisation's tokens, whose leaves' files stand in `src/token/`.
#[cfg(test)]
mod token {
    mod lines;
}
#[cfg(test)]
mod up;
#[cfg(test)]
mod words;
