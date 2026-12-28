// SPDX-License-Identifier: Apache-2.0
//! A read across keys, as a caller names it.

/// A read across keys: the keyed tables whose rows of every key one role reads, in a transaction bound to none, each by a permissive policy for `SELECT` alone, which takes no check, for that role alone, whose expression is that none is bound, `nullif(current_setting(…, true), '') IS NULL` over the setting [`Bound::SETTING`](crate::Bound::SETTING). A bound transaction of the role reads its key's rows alone, as every role's does, since that policy lets none through there.
#[derive(Clone, Copy, Debug)]
pub struct Across<'a> {
    /// The tables that the read takes, each as Postgres writes its name, with its schema where the search path does not reach it.
    pub tables: &'a [&'a str],
    /// The one role that the read is for, of which no other role but a superuser is a member.
    pub role: &'a str,
}
