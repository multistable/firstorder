# firstorder

**A production system for software: the factory runs itself, and you decide where it goes.**

> **Not ready. Do not use it yet.** firstorder is being built in the open, and nothing in it is released. Names, formats and commands change without notice. Each merge to `main` publishes the program's image and its Helm charts, and PyPI may hold development builds of `firstorder-cli`; the other packages listed below hold no code.

## What is coming

firstorder will turn what a system developer intends into change that is merged, deployed and proven, at the volume agents make possible, while the developer stays in control of what is being built. Agents do the work. The developer decides what it aims at, sees any part of it, and re-aims it while it runs. Every station is measured, and the record of work and its data belong to the team. It will be one program, with a command line that agents and people both use.

[The charter](docs/charter.md) says what firstorder is for, the ten principles that every decision about it is held to, and what it will never do.

## The names

These are the names that firstorder's packages carry. Until the first release, each name on crates.io, PyPI and npm holds a placeholder with no code, built from [`packaging/names/`](packaging/names/), and PyPI may also hold development builds of `firstorder-cli`, each under a pre-release version; the names on GitHub's container registry hold what each merge publishes. [`packaging/README.md`](packaging/README.md) says how the program is taken today.

| Registry | Name | What it is for |
|---|---|---|
| crates.io | `firstorder` | the program |
| crates.io | `firstorder-cli` | the program's commands |
| PyPI | `firstorder-sdk` | the Python client, and the kit that extensions are written with |
| PyPI | `firstorder-cli` | the program, as a wheel that carries it |
| PyPI | `firstorder-claude` | the Claude agent |
| npm | `firstorder` | the TypeScript client |
| GitHub's container registry | `ghcr.io/multistable/firstorder` | the program, as a container image |
| GitHub's container registry | `ghcr.io/multistable/charts/` | the Helm charts, each under a name of its own |

## Taking part

Open an issue to ask or to propose.

firstorder's own code is licensed under [Apache-2.0](LICENSE), and stays under an open-source licence, as [`GOVERNANCE.md`](GOVERNANCE.md) commits.
