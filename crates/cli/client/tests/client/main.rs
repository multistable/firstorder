// SPDX-License-Identifier: Apache-2.0
//! The client, as the command line meets it: over a stand-in transport, which answers what each test gives it. HTTP itself is held by the host's tests, which open a socket.

#[cfg(test)]
mod answers;
#[cfg(test)]
mod credentials;
#[cfg(test)]
mod feed;
#[cfg(test)]
mod ids;
#[cfg(test)]
mod pool;
#[cfg(test)]
mod ready;
#[cfg(test)]
mod turn;
