// SPDX-License-Identifier: Apache-2.0
//! What every endpoint does alike, asked as a context's `api` asks it: what is read of a request, in `read`, but for the one credential that it shows, in `credential`, its body of JSON, in `json`, and a command, in `command`, how an answer is written, in `answer`, what is asked of a person's browser, and given it, in `browser`, the log line of a request that the program failed, in `logged`, how an endpoint is mounted and its work ends, in `mount`, and what a refusal's fix may name, in `fixes`. That every endpoint of the program takes its steps in the one order is held over the built program, by the host's tests.

#[cfg(test)]
mod answer;
#[cfg(test)]
mod browser;
#[cfg(test)]
mod command;
#[cfg(test)]
mod credential;
#[cfg(test)]
mod fixes;
#[cfg(test)]
mod json;
#[cfg(test)]
mod logged;
#[cfg(test)]
mod mount;
#[cfg(test)]
mod read;
