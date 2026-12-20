# Where this tool comes from

The tool began as a copy of two others, and is changed here. `REUSE.toml` names whose each file is.

| From | At | What |
|---|---|---|
| [kinegraph](https://github.com/multistable/kinegraph)'s `tools/xtask` | `8b7b565e77aff84f8a2979ea6ede027cc06967e8` | The program: the words it takes, the members and their checks, how a tool is run and stopped, how the pinned tools are kept, how its report is read, the sum of a run, the frame of the map, the size of a folder, most rules of `rules/`, the planted faults and the tests that plant them |
| [munus](https://github.com/multistable/munus)'s `tools/xtask` | `e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb` | The rules' ids and words, what an entry of `rules.toml` holds, the form of `explain`'s answer, how cargo-deny's report is read, the token that proves the scan for secrets, the rules TEST-002 and TEST-017 of `rules/`, and the ideas of the known findings, of the weakened tests and of the shapes that only grow |
| munus's `tools/xtask/src/ci` and `.github/workflows/ci.yml` | `21c629d7dfd0cb433554f2958fdadfdf7690979c` | The jobs of CI, the plan that says what a run owes, and `ci-ok`, which reads the run's own list of jobs |
| [ordy](https://github.com/multistable/ordy)'s `.github/workflows/ci.yml` | `decee970da9a4dbe318b07f5bfa0e2aabfc1d071` | The planner of the base, asked from its own tree beside the change's |
| munus's `tools/xtask`, by way of kinegraph's | `5ab447bd31afb14566779abdb615758c324d802e` | The form of a finding, what a compiler's message becomes, and how a tool that failed is told from one that judged |
| munus's `tools/xtask/src/stages/nextest/containers.rs` and `postgres.rs` | `360605d77cbefd7af2b0ad92eb6a412a4a1fc672` | The throwaway Postgres that `verify` starts for the tests that need one: its container's settings and name, the image's pull and its tries, the asking whether the server answers, the address the tests take, a caller's own server, and the words where none can be had |
| kinegraph's `tools/xtask/src/land.rs` | `5c02834e974e5facb296e7e423539c949ee75735` | The rule that a record of a read counts for a later head where git merges the read commit with `main`, with no resolution by hand, into the head's tree, by `git merge-tree --write-tree`; the move that a refusal of it gives; and the order that judges no record on a head that is behind `main` |

What differs, and why:

- The rules are data, in `rules.toml`, and not code, so that a rule is added in one place and a person can read the list.
- Every lint that the root `Cargo.toml` switches on has a planted fault, which a test holds. The programs among the faults show one lint each, and the planted crate shows what only a library or a manifest can do wrong.
- The map is read by the form of this repository's `crates/map.toml`, which says for each row, context and layer what it may import.
- A weakened test is read from the syntax, by ast-grep, and a test that moves to another file is the same test.
- The hooks of a session, and what their guard refuses, are ordy's, at `a4f19c041f1d625e6ce92c22afe5995732b6aee3`, written anew and smaller: the guard is a check against a slip, and no wall. Until the program is built, the shell script that starts them refuses a command by the words it holds alone, read from the input as far as the field after it.
- The readers of Python's and TypeScript's tools are left out until the repository holds such code.
- `land` holds every record to the rule, two of them for a held path, where kinegraph's holds the newest record alone. It says every refusal at once, where kinegraph's stops at the first, and, as there, it judges no record on a head that is behind `main`. A record names a commit by its full id, and never by a name that git would resolve. The head and the read commit are fetched by their ids, one at a time, and only where a record names a commit other than the head. A git that cannot read the head's tree, or end the merge with a tree or a conflict, is a tool that failed, where kinegraph's counts the record for nothing.
- The image of the throwaway Postgres is a row of `tools.toml` beside the tools, refused with no digest, and not a key of the tool's manifest; the server's crate is told by its member, from what cargo lists, and the container goes where the run is told to end as well. Its server takes a password made for each run, where munus's trusts every connection on the loopback address, which another process of the machine reaches too. Whether the server answers is asked in one wait inside the container, under one limit, and not in a series of askings, each a call of its own.
