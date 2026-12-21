# access

Who is asking, and what they may do. access is a generic context, and the lowest of [the four](contexts.md#3-the-order): every context asks it, and it uses none.

## Language

Owns:

- **actor**: who did an act: a person, an agent or the platform, which is the program acting for itself.
- **identity**: an actor's name in an outside place, by which a connector knows the person who wrote there.
- **token**: what a caller shows in order to act as an actor, until it ends: a person's own, a turn's for one card and one attempt, an extension's or a connector's.
- **kind (of a token)**: whom a token is given to, which says how long it lasts: a laptop's, today the one kind, lasts 30 days. A session's kind is the other, below.
- **first token**: the token that `serve --first-token` keeps for the first owner that the policy lists, where no owner holds one that has not ended: an install's way in before anyone has signed in.
- **kind (of session)**: what a session may read and do, as the policy states it: building is one kind, and investigating another.
- **scope**: what a piece of work may reach: the repositories to clone, and the paths that it may change.
- **read class**: how restricted a piece of data is, which decides who may read it.
- **role (of a person)**: what a person may do: an owner's, an engineer's, a reporter's or a guest's part.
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
3. An address is one actor, whatever case the policy writes it in, and keeps the first id given for it. Held by `an_address_in_two_cases_is_one_person`, in [`people.rs`](../../crates/contexts/access/domain/tests/domain/people.rs), and `an_address_keeps_the_first_id_given_for_it`, in the suite's [`actors.rs`](../../crates/contexts/access/ports/src/suite/actors.rs).
4. The first token is kept for the first owner that `people.toml` lists, and only where no owner holds a token that has not ended by the unit's time, asked in the unit that keeps it, under a lock that a second unit waits for, so that of two at once one keeps it. `serve --first-token` writes it, with the server's address, to a new file readable by its owner alone, before the unit is kept, and refuses a file that exists. Held by `the_first_token_is_kept_for_the_first_owner_once` and `no_first_token_is_kept_where_another_owner_holds_a_live_one`, in [`first.rs`](../../crates/contexts/access/application/tests/application/first.rs), `of_two_units_that_ask_at_once_the_second_waits_and_finds_the_token_live`, in the suite's [`tokens.rs`](../../crates/contexts/access/ports/src/suite/tokens.rs), and `serve_writes_the_first_token_once` and `a_first_tokens_file_that_exists_is_refused_and_no_token_is_kept`, in [`first_token.rs`](../../crates/hosts/firstorder/tests/firstorder/first_token.rs).
