# Where this tool comes from

The tool began as a copy of two others, and is changed here. `REUSE.toml` names whose each file is.

| From | At | What |
|---|---|---|
| [kinegraph](https://github.com/multistable/kinegraph)'s `tools/xtask` | `8b7b565e77aff84f8a2979ea6ede027cc06967e8` | The program: the words it takes, the members and their checks, how a tool is run and stopped, how its report is read, the sum of a run, the planted faults and the tests that plant them |
| [munus](https://github.com/multistable/munus)'s `tools/xtask` | `e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb` | The rules' ids and words, what an entry of `rules.toml` holds, and the form of a finding and of `explain`'s answer |

What differs, and why:

- The rules are data, in `rules.toml`, and not code, so that a rule is added in one place and a person can read the list.
- Every lint that the root `Cargo.toml` switches on has a planted fault, which a test holds. The programs among the faults show one lint each, and the planted crate shows what only a library or a manifest can do wrong.
- The readers of Python's and TypeScript's tools are left out until the repository holds such code.
