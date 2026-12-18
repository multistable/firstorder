// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

impl Said {
    fn is_done(&self) -> bool {
        // The fault: a new case would be taken as no match.
        matches!(self, Self::Done)
    }
}
