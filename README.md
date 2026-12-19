# firstorder

**An agent factory: work goes from a request to a merged change, with agents working and people deciding.**

> **Not ready. Do not use it yet.** firstorder is being built in the open, and nothing in it is released. Names, formats and commands change without notice, and the packages listed below hold no code, except that PyPI may hold development builds of `firstorder-cli`.

## What is coming

firstorder will take a piece of work from the request that asks for it to the change that is merged. Agents do the work; people decide what is asked for, what is accepted and what merges. It will be one program, with a command line that agents and people both use.

## The names

These are the names that the project's packages will carry. Until the first release, each holds a placeholder with no code, built from [`packaging/names/`](packaging/names/); PyPI may also hold development builds of `firstorder-cli`, each under a pre-release version ([`packaging/README.md`](packaging/README.md#on-pypi)).

| Registry | Name | It will hold |
|---|---|---|
| crates.io | `firstorder` | the program |
| crates.io | `firstorder-cli` | the program's commands |
| PyPI | `firstorder-sdk` | the Python client, and the kit that extensions are written with |
| PyPI | `firstorder-cli` | the program, as a wheel that carries it |
| PyPI | `firstorder-claude` | the Claude agent |
| npm | `firstorder` | nothing planned: it is held so that the name leads here |

## Taking part

Open an issue to ask or to propose.

firstorder is licensed under [Apache-2.0](LICENSE).
