// SPDX-License-Identifier: Apache-2.0
//! A scripted turn in a test's memory, against a server that answers what each test gives it and a clock that only its waits move: what it plays and says, how it ends, what it does where no answer comes, and what it does as it waits. What it reads and keeps on a disk, its signal and its exit are held by the host's tests, which start the built program.

#[cfg(test)]
mod ends;
#[cfg(test)]
mod made;
#[cfg(test)]
mod plays;
#[cfg(test)]
mod tries;
#[cfg(test)]
mod waits;
