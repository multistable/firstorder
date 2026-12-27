/// `card move` and `card link` send the revision of the card that `--expect` names, print it among their arguments, and offer it again in the line to run again.
///
/// Scenario: `card move ABC-1 working --expect 3 --key k5` runs against a server that nothing answered; then `card link ABC-1 --kind pull --address example/widgets#12 --expect 3`, under a new key `k1`, against one that answers what a command committed.
///
/// Expected behavior:
/// - each call expects the revision 3, and each line prints `expect` 3 among its arguments;
/// - each is `away`, exit 7, and its first next action is the same line: the move's with `--expect 3 --key k5`, the link's with `--expect 3 --key k1`.
#[test]
fn move_and_link_send_the_revision_that_they_expect() {
    let away = || Box::new(nothing_answered());
    let server = recording(vec![Err(away()), Err(away())]);

    let moved = answered("card move ABC-1 working --expect 3 --key k5", &server);
    let linked = answered(
        "card link ABC-1 --kind pull --address example/widgets#12 --expect 3",
        &server,
    );

    let calls = server.calls();
    assert_eq!(calls.len(), 2);
    for call in &calls {
        assert_eq!(call["expect"], 3, "{call}");
    }
    assert_eq!(moved.0, 7);
    assert_eq!(moved.1["error"]["code"], "away");
    assert_eq!(moved.1["args"]["expect"], 3);
    assert_eq!(
        first(&moved.1),
        "firstorder card move ABC-1 working --expect 3 --key k5"
    );
    assert_eq!(linked.0, 7);
    assert_eq!(linked.1["error"]["code"], "away");
    assert_eq!(linked.1["args"]["expect"], 3);
    assert_eq!(
        first(&linked.1),
        "firstorder card link ABC-1 --kind pull --address example/widgets#12 --expect 3 --key k1"
    );
}
