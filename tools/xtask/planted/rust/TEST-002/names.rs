// SPDX-License-Identifier: Apache-2.0
//! No fault: names that read nothing.

/// It holds.
///
/// Scenario: it is run.
///
/// Expected behavior:
/// - it holds.
#[test]
fn it_names() {
    assert_eq!(std::net::Ipv4Addr::LOCALHOST.octets()[0], 127);
    assert_eq!(std::process::ExitCode::SUCCESS, std::process::ExitCode::SUCCESS);
    assert!(process::step(env::Given::default()).is_ok());
    assert!(said.stdout().is_empty());
    assert!(card.metadata().is_some());
    assert!(tree.exists());
    assert!(text.contains("fs::write("));
}
