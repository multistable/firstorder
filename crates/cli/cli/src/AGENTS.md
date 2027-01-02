The leaves of the command line: each command, by its name.

The folder `src/` of the crate `cli/`, whose [hub](../AGENTS.md) holds its rules.

## Language

Owns:

- **`describe`**: the command that says what the program is, and its parts, or one command whole, as `--help` after its words does.
- **`search`**: the command that lists those that fit an **intent**, a caller's aim, best first.
- **`dev cases`**: the command that answers each case of standard input by its rule.
- **`dev read`**: the command that asks the forge for each pull named, as `read.rs` says.
- **`dev guards`**: the command that says what guards each repository named, for whoever sets the program up, as `read/guards.rs` says.
- **`dev replay`**: the command that replays the log of every organisation of a database, and holds it to its chain, writing nothing.
- **commands of organisations**: `migrate`, `org create`, `org invite`, `org list` and `automation create`.
- **`org show`**: the command that says how its caller's own organisation stands, as the server answers it: the one of the group `org` that reaches no database.
- **token commands**: the group `token`: `token list`, a page of the tokens that have not ended, in the order of their ids; and `token end`, which ends one before its time, by its id.
- **`permission list`**: the command that lists the published permissions, not what its caller holds.
- **`pool run`**: the command that runs the runner (of a pool) of one pool in the cluster that it is in, as its sentence says whole, and ends where another takes its place.
- **`policy check`**: the command that reads a folder's policy, as `policy::held` says whole.
- **`policy show`**: the command that gives the policy in force, whole, as the server answers it.
- **repository commands**: the group `repository`, which reads the repositories of the policy in force as objects: `repository list`, a page of them in the order of their ids; and `repository get`, one by its id.
- **`serve`**: the command that runs one `Part`, as its sentence says whole.
- **`up`**: the command that brings the program up on one machine, as its sentence says whole.
- **`doctor`**: the command that asks the server whether it is ready and whom it takes its caller for, or, run by a turn, for that turn's card, and says what it found, as its sentence says whole. **check (of `doctor`)**: one thing that it looks at, an entry of `CHECKS`, told by its name whatever another finds. Board owns another **check**.
- **`smoke`**: the command that makes one **walk** over a server that is up, as its sentence says whole, and closes the card that it made; where that card still stands open, the run was killed, or the server did not close it: close it. It refuses a turn, which closes no card that it creates.
- **`feed`**: the command that reads one page (of the feed), at most as many items as `--limit` says, and says where the next begins.
- **skill (of the program)**: a page that the program carries and that teaches an agent to work by it, which `skill show` gives and `skill install` writes into a repository.
- **stamp (of a skill)**: the version of the program that wrote a skill's page, and a digest of the page with that version, by which `skill install` tells whether either was changed since.
- **card commands**: the group `card`, each one call of the client, naming a card by its id or key, but `card list`, which lists a page of the open ones, as board's law 69 says, those of a hidden board only where `--board` names it. `card show` leaves out the view's `may`, which a page draws its acts by and `--detail full` adds. `card why` says why one waits, and offers what an engineer's laptop may do about it, and never a person's own act. One that writes sends the board's command of its name, or `set-owner` by `card assign --owner`, under `--key`'s key, else a new one from `Keys`, printed; the same line under the same key is the same command, and a `create` whose id another key's card holds is refused `duplicate`. To a turn that runs one, each offers lines on the turn's own card alone, or the same line again where it may pass.
- **ask commands**: the group `ask`, which reads: `ask list`, a page of the asks that wait for the caller, or of every one that waits on `--card`, as board's law 71 says; and `ask show`, one ask of a card, as the card's view tells it. A card command puts an ask, answers it or withdraws it.

Reads from others, each in its owner's sense: [the crate's hub](../AGENTS.md), command (of the command line), leaf, flag and group (of commands), and what that hub reads; [the hub of what a server says](../../../wire/src/serve/AGENTS.md), walk, line (of `doctor`) and level (of a line); [`access.md`](../../../../docs/spec/access.md), token and id (of a token); [`board.md`](../../../../docs/spec/board.md), ask, feed, hidden (of a board) and policy (told whole); [`flow.md`](../../../../docs/spec/flow.md), pool, runner (of a pool) and state (of an organisation); and [board's hub](../../../contexts/board/AGENTS.md#language), page (of the feed).
