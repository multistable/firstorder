// SPDX-License-Identifier: Apache-2.0
//! The endpoint that the forge sends its deliveries to, asked with no network, over a stand-in for what takes a delivery in: what each is answered, in `answers`, how many are held at once and for how long, in `bounds`, and the log line of each, in `logged`; the stand-in, and how a request is made, are in `asking`. The same endpoint over the program's own stores is in the host's tests, in `tests/engine/engine/arrivals/received.rs`, and over the built program in `tests/firstorder/serve/deliveries.rs`.

#[cfg(test)]
mod answers;
#[cfg(test)]
mod asking;
#[cfg(test)]
mod bounds;
#[cfg(test)]
mod logged;
