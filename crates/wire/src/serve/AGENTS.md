What `serve`, `up` and `smoke` say and answer, what `/readyz` answers of the program, and the credentials file.

The module `serve/` of the crate `wire/`, whose [hub](../../AGENTS.md) holds its rules.

## Language

Owns:

- **served**: `serve`'s answer, `Served`: any `listened`. **up (its answer)**: `Up`: `listened`, `organisation`, `person`, its admin. **saying**: a line before an answer, by `said`: `Saying`, `Whom`; first, of either, `listening` or `beating`.
- **walk**: a card's way from its creation to its turn's end and its close, by `smoke`'s answer, `Smoke`, or how far it came where it failed, `Unfinished`. **step (of a walk)**: one part of it, `Step`, as a line of the log shows it, `Walked`. Another sense than flow's **step**.
- **readiness**: what `/readyz` answers: by its status, whether the program can serve; and beside it, the same ready or not, which build the program is, `Readiness`. **build (of the program)**: one compiled program, told by its `version` and by its `build`: the commit that a merge's program was built from, or `unreleased`, said of every other.
- **credentials (file)**: as TOML, `url` and `token`, `Credentials`, and any `others`: `CredentialsFile`.

Reads from others, each in its owner's sense: [`cli/cli/`](../../../cli/cli/AGENTS.md)'s hub, command; [`access.md`](../../../../docs/spec/access.md), organisation and token; and [`flow.md`](../../../../docs/spec/flow.md), engine, beat, lease and stand by.

Never says: lane; ledger.
