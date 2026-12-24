// SPDX-License-Identifier: Apache-2.0
//! A database that no server answers, which the built program's tests and the program's own both name: written once here and reached by both.

/// An address of a database whose socket's folder does not exist, which no server answers at once.
pub(crate) const NOWHERE: &str =
    "postgres:///firstorder?host=/firstorder-no-such-folder&user=nobody";
