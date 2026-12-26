/// `card move` and `card link` send the revision of the card that `--expect` names, print it among their arguments, and offer it again in the line to run again.
///
/// Scenario: `card move ABC-1 working --expect 3 --key k5` runs against a server that nothing answered; then `card link ABC-1 --kind pull --address example/widgets#12 --expect 3` against one that answers what a command committed.
///
/// Expected behavior:
/// - each call expects the revision 3, and each line prints `expect` 3 among its arguments;
/// - the move is `away`, and its first next action is the same line, `--expect 3 --key k5`;
/// - the link exits 0.
#[test]
fn move_and_link_send_the_revision_that_they_expect() {
    let away = Stop {
        refusal: Box::new(Refusal::new(Code::Away, "Nothing answered.")),
        fix: Some("Send it again under the same key.".to_owned()),
    };
    let server = recording(vec![
        Err(Box::new(away)),
        Ok(answering(sample::<Committed>())),
    ]);

    let moved = answered("card move ABC-1 working --expect 3 --key k5", &server);
    let linked = answered(
        "card link ABC-1 --kind pull --address example/widgets#12 --expect 3",
        &server,
    );

    let calls = server.calls.borrow();
    assert_eq!(calls.len(), 2);
    for call in calls.iter() {
        assert_eq!(call["expect"], 3, "{call}");
    }
    assert_eq!(moved.0, 7);
    assert_eq!(moved.1["args"]["expect"], 3);
    assert_eq!(
        first(&moved.1),
        "firstorder card move ABC-1 working --expect 3 --key k5"
    );
    assert_eq!(linked.0, 0);
    assert_eq!(linked.1["args"]["expect"], 3);
}
