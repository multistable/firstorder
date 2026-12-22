# access

Who is asking, and what they may do. access is a generic context, and the lowest of [the four](contexts.md#3-the-order): every context asks it, and it uses none.

## Language

Owns:

- **actor**: who did an act: a person, an agent or the platform, which is the program acting for itself.
- **identity**: an actor's name in an outside place, by which a connector knows the person who wrote there.
- **token**: what a caller shows in order to act as an actor, until it ends: a person's own, a turn's for one card and one attempt, an extension's or a connector's.
- **kind (of a token)**: whom a token is given to, which says how long it lasts: a laptop's, today the one kind, lasts 30 days. A session's kind is the other, below.
- **hash (of a token)**: the sha256 of a token's text, by which a store keeps the token, and which signs nobody in.
- **address (of a person)**: a person's email address as access keeps it, its case folded, so that a person is one actor whatever case the policy writes it in. Utils owns **address (of a database)**.
- **platform (an actor)**: the actor that is the program acting for itself, an actor of its own kind and no person: an install has one, which no address names, kept with the first id given for it (`platform`).
- **store**: what keeps the actors, each person by their address and the platform by none, and the tokens, each by its hash alone, and reads the actors of the addresses that it is asked, outside any unit (`actors`). In this page store alone means this one; board owns **store** for what keeps its log and its cards.
- **failure (of the store)**: why the store did not do what it was asked, as one of four cases: busy, lost, misused and corrupt, none of them a race.
- **unit**: what the store writes in, which its caller begins and finishes: what is written in one is kept, or lost, whole.
- **bearer (of a token)**: the actor whose live token a request shows, with the token's kind. A request that shows no token, a text that is no token of ours, or a token that the store does not keep has no bearer, and nor has one whose token has ended, which is told apart. `Bearer`, `NoBearer`.
- **first token**: the token that `serve --first-token` keeps for the first owner that the policy lists, where no owner holds one that has not ended: an install's way in before anyone has signed in.
- **kind (of session)**: what a session may read and do, as the policy states it: building is one kind, and investigating another.
- **scope**: what a piece of work may reach: the repositories to clone, and the paths that it may change.
- **read class**: how restricted a piece of data is, which decides who may read it.
- **role (of a person)**: what a person may do: an owner's, an engineer's, a reporter's or a guest's part. An actor's is the one that the policy in force gives their address, and a guest's where it lists them not (`roles`, `role`).
- **reporter (a role)**: the role whose holder may only create cards, comment, and answer what is asked of them. Board owns **reporter (of a card)**, the person who asked for one, whatever their role.
- **sign-in**: a person signed in to the web pages.
- **caller**: who sends a command, as access knows them, one sort at a time: a person with their role (of a person), on a surface; a person's laptop, which acts as them; a turn of a kind of session, for one card, and whether its attempt is still live; an extension; a connector, acting for a person whom it identified; or the platform. The door that the act comes through, its via, follows from the caller.
- **surface**: where a person sends a command from, of the program's own two: the page or the command line.

Reads from below: nothing. access is the lowest context.

Translates at: where an outside identity is read: the one that a sign-in gives, or the one that a connector found, becomes an actor.

Never says: session, for a person signed in, which is a sign-in; lane; ledger.

## Laws

A law is a statement of this page that code keeps and a named test holds. It enters the page in the change that brings both.

1. A token is `fo_`, its kind, `_` and 43 characters of the URL-safe alphabet, and a store keeps it by its hash alone, the sha256 of its text, so that what a store holds signs nobody in. Held by `a_token_is_its_kind_and_43_characters` and `a_tokens_hash_is_the_sha256_of_its_text`, in [`tokens.rs`](../../crates/contexts/access/domain/tests/domain/tokens.rs), and `the_store_keeps_no_token_but_its_hash`, in [`shape.rs`](../../crates/contexts/access/infrastructure/tests/infrastructure/shape.rs).
2. A token lasts as long as its kind says from the time of the unit that kept it: a laptop's, 30 days. Read by its hash, it is not kept, ended or live, with its actor and its kind, by the database's clock in the statement that reads it; asked in a unit, it is live until the unit's time reaches its end. Held by `a_laptops_token_lasts_30_days`, in [`tokens.rs`](../../crates/contexts/access/domain/tests/domain/tokens.rs), and `a_token_is_read_as_not_kept_ended_or_live_by_the_databases_clock` and `a_token_is_live_until_its_kind_has_lasted_by_the_units_time`, in the suite's [`tokens.rs`](../../crates/contexts/access/ports/src/suite/tokens.rs).
3. An address is one actor, whatever case the policy writes it in, and keeps the first id given for it. Held by `an_address_in_two_cases_is_one_person`, in [`people.rs`](../../crates/contexts/access/domain/tests/domain/people.rs), and `an_address_keeps_the_first_id_given_for_it`, in the suite's [`actors.rs`](../../crates/contexts/access/ports/src/suite/actors.rs). The actors of the addresses asked are read outside any unit, each by its address, and an address that no unit kept an actor for is left out. Held by `the_actors_asked_are_those_that_a_unit_kept`, in the suite's [`actors.rs`](../../crates/contexts/access/ports/src/suite/actors.rs).
4. The first token is kept for the first owner that `people.toml` lists, and only where no owner holds a token that has not ended by the unit's time, asked in the unit that keeps it, under a lock that a second unit waits for, so that of two at once one keeps it. Its caller keeps it whole in one unit, which the caller begins and finishes, asking access's use case inside it. Held by `the_first_token_is_kept_for_the_first_owner_once` and `no_first_token_is_kept_where_another_owner_holds_a_live_one`, in [`first.rs`](../../crates/contexts/access/application/tests/application/first.rs), `of_two_units_that_ask_at_once_the_second_waits_and_finds_the_token_live`, in the suite's [`tokens.rs`](../../crates/contexts/access/ports/src/suite/tokens.rs), and `serve_writes_the_first_token_once`, in [`first_token.rs`](../../crates/hosts/firstorder/tests/firstorder/first_token.rs).
5. `serve --first-token` writes the first token, with the server's address, to a new file readable by the user that it belongs to alone before the unit begins, and refuses a file that exists, keeping nothing. It removes the file where nothing was kept: an owner holds a live token, the policy names no owner, or the unit failed before it was kept, or was refused. Where the unit's connection went as it was being kept, it is not known whether the token was kept, and the file is left, since a token kept that nobody holds would keep any other first token out until it ends: the refusal says so, and to use the token and, where it is refused, to remove the file and start again. Held by `a_first_tokens_file_that_exists_is_refused_and_no_token_is_kept` and `serve_writes_the_first_token_once`, in [`first_token.rs`](../../crates/hosts/firstorder/tests/firstorder/first_token.rs), and `a_token_kept_whose_answer_was_lost_stays_in_its_file`, `a_token_dropped_whose_answer_was_lost_stays_in_its_file`, `a_token_that_the_store_refused_to_keep_leaves_no_file` and `a_policy_that_names_no_owner_leaves_no_file`, in the host's [`tests.rs`](../../crates/hosts/firstorder/src/serve/first_token/tests.rs).
6. Access's migrations run before the board's, bottom-up, as the contexts import one another, so that a table of the board may name one of access's. Held by `serve_runs_accesss_migrations_before_the_boards`, in [`serve.rs`](../../crates/hosts/firstorder/tests/firstorder/serve.rs).
7. An actor's role (of a person) is the one that the policy in force gives their address, read at each request: a person whom the policy does not list is a guest, and so is one whom it listed once and lists no longer, whose actor and token stay. A person whom it lists and who has no actor yet holds no role, since no token is theirs. Held by `a_person_the_policy_does_not_list_is_a_guest`, in [`people.rs`](../../crates/contexts/access/domain/tests/domain/people.rs).
8. A request's token is read by its hash alone, outside any unit: none, a text that is no token of ours, or a token that the store does not keep signs nobody in, and a token that has ended is told apart, by the database's clock; a live one is its actor's, of its kind. Held by `a_live_tokens_bearer_is_its_actor_and_no_other_text_has_one`, in [`bearer.rs`](../../crates/contexts/access/application/tests/application/bearer.rs).
9. The platform's actor is one, and keeps the first id given for it; it has no address, so that the actor of an address is never the platform, and it holds no token, since a token is kept for the actor that an address finds. Held by `the_platform_keeps_the_first_id_given_for_it`, in the suite's [`platform.rs`](../../crates/contexts/access/ports/src/suite/platform.rs), and by the table's checks, which keep at most one platform and an address for each person and none for it.
