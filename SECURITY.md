# Security policy

## Reporting a vulnerability

Report a vulnerability through GitHub's private vulnerability reporting: on the repository's **Security and quality** tab, choose **Report a vulnerability**. The report and what follows it stay private between you and the maintainers, whom [`GOVERNANCE.md`](GOVERNANCE.md) names by their role. They are firstorder's security contacts, and this form is the one way to reach them about a vulnerability.

Do not report a vulnerability in a public issue, a pull request or a discussion.

## What happens to a report, and by when

Each time counts in days from your report.

- **Within 7 days**, a first answer: the report was read, and who will handle it.
- **Within 21 days**, an assessment: whether it is a vulnerability, how severe it is, and what will be done about it. A report that is not a vulnerability is closed with the reason.
- **Within 90 days**, a fix or a mitigation is released, and the advisory is published with it.
- A vulnerability stays under embargo for at most 90 days from the report. Where a fix is being made and needs longer, the embargo is extended once, and only if you agree. The advisory is published when the fix is released, or when the embargo ends, whichever comes first.
- The advisory is published through GitHub, with a CVE identifier that GitHub is asked for. It states the versions that the vulnerability affects and the version that fixes it, and it credits you if you wish.

## What is in scope

- The code of this repository: the program, its commands and its clients.
- Its workflows, and how its packages are built and published.
- A control that this repository's documents say is built, and that does not hold.

Out of scope: a weakness of a service that firstorder talks to, which is that service's to fix; a deployment's own settings; and a risk that [`docs/security/threat-model.md`](docs/security/threat-model.md) states as one that firstorder does not protect against.

## Supported versions

Nothing is released yet. Until the first release, a fix lands on `main` and reaches the next development build. After it, only the latest release receives fixes: a vulnerability is fixed in a new release, never in an older one.

## How firstorder is kept safe

[`docs/security/`](docs/security/threat-model.md) holds the threat model, the security architecture, who secures what in each way of running firstorder, and a hardening guide. Most of what they describe is designed and not built yet, and each page says which is which.
