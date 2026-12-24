# firstorder

**A production system for software: the factory runs itself, and you decide where it goes.**

> **Not ready. Do not use it yet.** firstorder is being built in the open, and nothing in it is released. Names, formats and commands change without notice, and the packages listed below hold no code, except that PyPI may hold development builds of `firstorder-cli`.

## What is coming

firstorder will turn what a system developer intends into change that is merged, deployed and proven, at the volume agents make possible, while the developer stays in control of what is being built. Agents do the work. The developer decides what it aims at, sees any part of it, and re-aims it while it runs. Every station is measured, and the record of work and its data belong to the team. It will be one program, with a command line that agents and people both use.

[The charter](docs/charter.md) says what firstorder is for, the ten principles that every decision about it is held to, and what it will never do.

## The names

These are the names that firstorder's packages will carry. Until the first release, each holds a placeholder with no code, built from [`packaging/names/`](packaging/names/); PyPI may also hold development builds of `firstorder-cli`, each under a pre-release version ([`packaging/README.md`](packaging/README.md#on-pypi)).

| Registry | Name | It will hold |
|---|---|---|
| crates.io | `firstorder` | the program |
| crates.io | `firstorder-cli` | the program's commands |
| PyPI | `firstorder-sdk` | the Python client, and the kit that extensions are written with |
| PyPI | `firstorder-cli` | the program, as a wheel that carries it |
| PyPI | `firstorder-claude` | the Claude agent |
| npm | `firstorder` | the TypeScript client |

## Taking part

Open an issue to ask or to propose.

firstorder's own code is licensed under [Apache-2.0](LICENSE), and stays under an open-source licence, as [`GOVERNANCE.md`](GOVERNANCE.md) commits.
