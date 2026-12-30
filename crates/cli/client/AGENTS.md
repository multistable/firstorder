The typed client of the server: each call carried once, and its answer read as the envelope of the published language, whatever its status, but a page of the feed, which is lines, each one object of JSON.

The crate `client/`, the package `firstorder-client`, of the row `cli`, whose [hub](../AGENTS.md) its rules join.

## Rules

- **A call is carried once:** no second try, no redirect followed, no proxy taken from the environment, and one bound, which `Http` is made with, from its connection to its answer's last byte, `CALL` for the card commands, `feed` and `policy show`, and a longer one of its own for a pool's runner; past it, or where no connection is made or it ends before an answer, and there alone, the call is `away`, whose fix the call words: a read is read again, and a create or a send is sent again under the same key, which the fix names, so that it is written once; a call of a pool has no key, and is made again as it was. Held by the host's tests of `Http`, in [`http.rs`](../../hosts/firstorder/tests/firstorder/cards/http.rs), since a test of this row opens no socket, the bound by `a_call_is_bounded_where_a_listener_never_answers`; and by the program's `no_proxy_is_taken_from_the_environment`.
- **What answers is read as an envelope, whatever its status, but a page of the feed, which is lines, each one object of JSON; and what is neither is the transport's to say:** `away` for a status of the 5xx kind, else `usage`, with its status in `details` and naming where the address came from; a body past wire's `LONGEST_ANSWER` is neither, and what answers in no HTTP is `usage`. The client reads no status. Held by `what_is_no_envelope_is_what_the_transport_says` here, and by the host's `what_is_no_envelope_is_refused_by_its_status` and `what_answers_in_no_http_or_past_the_bound_is_no_envelope`.
- **A result is read as its type and kept as the server wrote it,** so that what a newer server wrote, a field, a kind or a code, is printed as it came. Held by `a_reader_keeps_what_it_does_not_know`.
- **A page of the feed is whole, or it is refused:** the client reads of an item its `seq` alone, and of the end what it says, and keeps each as the server wrote it, so that an item that it does not know is handed on and never dropped; it cuts the page at the number of items that its caller gives, since the endpoint takes none, and then the end is its own; and an answer that breaks off before its end and before that number is what the transport says of an answer that is not the server's, since nothing would say how much is missing. A line that is neither an item nor an end, which a newer server may write, is passed over. Held by `a_page_holds_its_limit_and_goes_on_after_its_last_item`, `what_a_newer_server_wrote_in_a_page_is_kept_as_it_came` and `an_answer_that_breaks_off_before_its_end_is_no_page`.
- **The address and the token come both from the environment, where `FIRSTORDER_URL` is set, or both from the credentials file, never one of each, and an address from the environment with no token is refused `not_signed_in` before any call,** so that a token goes only to the address that it came with, and no call goes without one. The organisation whose endpoints are called is the one that the token's own text names, read once with the token by wire's `organisation_of`, so no flag or variable names it, and a token whose text names none is `usage`. The host's `main` reads the variables and the file and hands them to `found`; this crate reads no environment. A caller that has both already, as a pool's runner, gives them to `Server::given`, which judges them alike and names in a refusal the place that the caller names. Held by `a_server_that_is_given_is_judged_and_named_by_its_place`, `the_address_and_the_token_come_from_one_place` and `a_token_that_names_no_organisation_is_refused_before_any_call`, and by the program's `an_address_from_the_environment_goes_with_no_token_from_the_file` and `a_tokens_organisation_goes_with_that_token`.
- **No byte of the token leaves but in its header:** not in a refusal, its details or its fix, and not in a `Debug`: only `Server`, `Filed` and wire's `Credentials` have one that holds it, each written by hand. Held by the program's `no_byte_of_the_token_is_printed`; for a `Debug`, by `no_debug_writes_the_token` here and wire's `the_debug_of_credentials_writes_the_address_alone`.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/call.rs`](src/call.rs): `Call`, `Transport`, and what a transport answers.
- [`src/client.rs`](src/client.rs): `Client`, and `Read`, a result as read and as written.
- [`src/credentials.rs`](src/credentials.rs): `found`, where the server is and who calls it, and `Server::given`, for a caller that has both.
- [`src/feed.rs`](src/feed.rs): the read of the feed, a page put together from its lines.
- [`src/http.rs`](src/http.rs): `Http`, the transport, and `CALL`.
- [`src/ids.rs`](src/ids.rs): the ids made from a key.
- [`src/shell.rs`](src/shell.rs): `quoted`, a word of a line to run, in a next action or a fix, quoted for a shell.
- [`src/testing.rs`](src/testing.rs): `Answering`, the one stand-in server that answers calls and keeps them, under the feature `testing`, for this crate's tests and the command line's.

## Language

Owns:

- **client**: what makes each call of the card commands, of `feed`, of `policy show` and of a pool's runner, `Client`, and reads its answer: the result, as read and as written, or the refusal whole.
- **call**: one asking of the server, `Call`: a create, a send, a read of a card, a read of the feed, the read of the policy, or one of the four calls of a pool, at its endpoint, with what it carries; a send carries the revision that its caller expects, where it gives one.
- **response**: what answered a call, `Response`: its body as it came, and what the client says where that body is no envelope and, where the feed was read, no page of it either.
- **transport**: what carries one call to the server once, `Transport`, and says what answered it where that is no envelope and no page of the feed; `Http` is the one. Another sense than `api`'s transport, which an endpoint adapts.
- **stop (of a call)**: why a caller, the command line or a pool's runner, did not get what it asked, `Stop`: a refusal and what to do about it, as the server wrote them, or as the client says them where the server wrote none, so its fix may be absent. It is the client's sense of the command line's **refused (by a part)**, whose fix a part always gives.
- **source (of a server)**: where the address and the token of the server that is called were both found, `Source`: in the two variables, or in the credentials file at its path; or the place that a caller names, where it gives both.
- **filed (of the credentials file)**: how the host found that file where it looks for it, `Filed`: missing, open to others than its owner, not read, with why, read whole, or read in its first credentials alone, where one of its others is none. The last two alone give a server, each its first.
- **reach (of the credentials file)**: whether anything can be reached at the path of that file where it is not read, `Reach`, by which the fix says to move the file away, or to mend its folder where the path is barred.
- **id from a key**: the id of the card that `card create` makes, of each piece's that `card split` makes, of the comment that `card comment` makes, of the link that `card link` makes, or of the ask that `card ask` makes: a UUID of version 8, the name-based form over SHA-256 that RFC 9562 shows, over the namespace of URLs and the name `card <key>`, `piece <n> <key>`, from 1 in the pieces' order, `comment <key>`, `link <key>` or `ask <key>`. It is the command line's rule, not wire's.

Reads from below: from `wire`, envelope, refusal, code and credentials (file); from the board's page, card view, committed (of a command), key (of a command), key (of a card), expect (of a command), revision, feed and policy (told whole), and from board's hub, page (of the feed), each of which `wire` publishes; and from flow's page, runner (of a pool), pool and call (of a pool). Each keeps its owner's sense.
