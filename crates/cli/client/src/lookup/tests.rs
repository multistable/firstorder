// SPDX-License-Identifier: Apache-2.0
//! What a lookup that gave no address is told as. Held here since no caller can show a lookup that runs out of its time, but by waiting for one; that a name which nobody holds is not found is held over the real lookup, by the host's tests of `Http`.

use super::told;

/// A lookup that failed is a name that was not found, and one that ran out of its time never is, since another try may find the name.
///
/// Scenario: a lookup gives no address since its call's time ended, since the address does not read, and by an error of the system's.
///
/// Expected behavior:
/// - the first two are told as the library told them;
/// - the third is a name that was not found.
#[test]
fn a_lookup_that_ran_out_of_its_time_is_no_name_that_was_not_found() {
    let late = told(ureq::Error::Timeout(ureq::Timeout::Global));
    let unread = told(ureq::Error::BadUri("no host".to_owned()));
    let failed = told(ureq::Error::Io(std::io::Error::other("no such name")));

    assert!(
        matches!(late, ureq::Error::Timeout(ureq::Timeout::Global)),
        "{late:?}"
    );
    assert!(matches!(unread, ureq::Error::BadUri(_)), "{unread:?}");
    assert!(matches!(failed, ureq::Error::HostNotFound), "{failed:?}");
}
