/// `check.set` puts a new check on the card with the line's actor as its setter, and replaces the state of one of its subject and name, keeping its setter.
///
/// Scenario: the platform sets `ci` pending on a card with no checks; a build's turn sets `ci` passed on a card where the platform set it pending, beside `lint`.
///
/// Expected behavior:
/// - the first card holds `ci` pending, set by the platform, its setter;
/// - the second holds `ci` passed, the platform still its setter, and `lint` as it was;
/// - each is at revision 2.
#[test]
fn check_set_puts_or_replaces_the_check_and_keeps_its_setter() {
    let platform = Caller::Platform { actor: id(70) };
    let set_by = |setter, set| Check { setter, set };
    let start = Card {
        checks: vec![
            set_by(id(70), set("ci", CheckState::Pending)),
            set_by(id(50), set("lint", CheckState::Failed)),
        ],
        ..card()
    };

    assert_eq!(
        fold(
            Some(card()),
            &platform,
            &Event::CheckSet(set("ci", CheckState::Pending))
        ),
        Some(Card {
            checks: vec![set_by(id(70), set("ci", CheckState::Pending))],
            revision: revision(2),
            ..card()
        })
    );
    assert_eq!(
        fold(
            Some(start),
            &turn(Kind::Build, Attempt::Live),
            &Event::CheckSet(set("ci", CheckState::Passed))
        ),
        Some(Card {
            checks: vec![
                set_by(id(70), set("ci", CheckState::Passed)),
                set_by(id(50), set("lint", CheckState::Failed)),
            ],
            revision: revision(2),
            ..card()
        })
    );
}
