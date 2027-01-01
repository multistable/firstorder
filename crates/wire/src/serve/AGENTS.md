What `serve`, `up`, `smoke`, `pool run`, `doctor` and `/readyz` say, credentials files, and an attempt's token.

The module `serve/` of the crate `wire/`, whose [hub](../../AGENTS.md) holds its rules.

## Language

Owns:

- **served**: `serve`'s answer, `Served`: any `listened`. **up (its answer)**: `Up`: `listened`, `organisation`, `person`, its admin. **saying**: a line before an answer, by `said`: `Saying`, `Whom`, `OpenAt`; first, of the first two, `listening` or `beating`; of `pool run`, `registered`, its one: the `organisation`, the `pool`, the `namespace` and the `runner`, by its id. **ran (of a pool's runner)**: `pool run`'s answer, `PoolRan`: how the runner `ended`, `RunnerEnd`: `Retired`, or `RetiredUnheard`, where nothing answered that it retires.
- **walk**: a card's way from its creation to its turn's end and its close, by `smoke`'s answer, `Smoke`, or how far it came where it failed, `Unfinished`. **step (of a walk)**: one part of it, `Step`, as a line of the log shows it, `Walked`. Another sense than flow's **step**.
- **line (of `doctor`)**: one thing that a check of `doctor` found, `DoctorLine`, in its answer, `Doctor`: its level, what it is about, a sentence, and the command that mends it, where the program has one. **level (of a line)**: how that thing stands, `LineLevel`: ok, warn, fail, or not known, where nothing could be read, which is no sign that all is well.
- **readiness**: what `/readyz` answers: by its status, whether the program can serve; and beside it, the same ready or not, which build the program is, `Readiness`. **build (of the program)**: one compiled program, told by its `version` and by its `build`: the commit that a merge's program was built from, or `unreleased`, said of every other.
- **credentials (file)**: as TOML, `url` and `token`, `Credentials`, and any `others`: `CredentialsFile`.
- **text (of an attempt's token)**: how flow's attempt token is written, `AttemptText`: no other code of the program takes one apart or puts one together.

Reads from others, each in its owner's sense: [`cli/cli/`](../../../cli/cli/AGENTS.md)'s hub, command, and its [`src/`](../../../cli/cli/src/AGENTS.md)'s, check (of `doctor`); [`access.md`](../../../../docs/spec/access.md), organisation and token; and [`flow.md`](../../../../docs/spec/flow.md), engine, beat, lease, stand by, pool, runner (of a pool) and its retire.

Never says: lane; ledger.
