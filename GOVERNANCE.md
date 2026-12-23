# Governance

## Who holds the project

The project is owned and published by the organisation that holds its repository on GitHub. It has one maintainer today.

## Who decides what

- **The maintainer** approves the project's intent, its public contracts, each release and each change to who may approve one.
- **The project's agents** write changes and merge them, as below. [`CONTRIBUTING.md`](CONTRIBUTING.md) says how a reader tells what an agent wrote.
- **Whoever administers the repository,** the maintainer today, can change the rules that guard `main`.

## The rules that guard `main`

- A change arrives by pull request, and is squashed when it merges. Deletion and force pushes are refused.
- Review threads are resolved before a change merges.
- A change to a held path waits for the maintainer's approval on GitHub where someone else opened it. The held paths are the files that judge a change, the page of the contexts and the licences: [`.github/CODEOWNERS`](.github/CODEOWNERS) lists them.
- The maintainer, as the repository's administrator, can merge a pull request past the rule on reviews, its open threads included. The project's agents work under the same account, so for them it is this page that forbids it, and not GitHub. Deletion and force pushes are refused to everyone.

## Who merges

The maintainer has authorised the project's agents to merge a change once its checks pass and someone who did not write it has read it. The project's agents open and merge their changes under the maintainer's account. An agent approves no review. Every release waits for the maintainer in person.
