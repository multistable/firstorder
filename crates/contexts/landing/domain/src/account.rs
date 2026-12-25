// SPDX-License-Identifier: Apache-2.0
//! Whether an account is the program's own, which every rule that asks who opened a pull reads here alone.

use wire::landing::{Account, Login};

/// Returns whether `account` is the program's own, `program`: a bot of that login, compared as it is written, and never a person.
pub(crate) fn ours(account: &Account, program: &Login) -> bool {
    match account {
        Account::Bot(login) => login == program,
        Account::Person(_) => false,
    }
}
