/// A token kept in a unit that has not locked the tokens is misused, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_without_the_tokens_lock_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_kept_without_the_tokens_lock_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A token kept in a unit that has not locked the tokens is misused, and keeps nothing.
///
/// Scenario: a unit keeps the owner's actor and then their token 1 without asking whether they hold a live one; a later unit asks it.
///
/// Expected behavior:
/// - the keep is `Misused`;
/// - the owner holds no live token.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_kept_without_the_tokens_lock_is_misused<S: Stores>(stores: &S) {
    let store = stores.store();
    let grace = email("grace@example.com");
    let unit = stores.begin(at(0, 0)).await;
    let (unit, owner) = sure(store.actor(unit, &grace, actor(1)).await, "actor");
    let misused = store
        .keep_token(unit, &token(1).hash(), owner, TokenType::Laptop)
        .await
        .err();
    let unit = stores.begin(at(1, 0)).await;
    let (_, live) = sure(store.live(unit, slice::from_ref(&grace)).await, "live");

    assert_eq!(case(misused.as_ref()), Some("Misused"));
    assert!(!live, "nothing was kept");
}
