What the runner of a pool asks of a cluster, for the attempts that the pool runs there.

The module `src/cluster` of the crate `runner/`, whose [hub](../../AGENTS.md) its rules join.

## Rules

- **A cluster is asked through `kube` in `src/cluster` alone, which hands on no type of its** ([why](../../../../../docs/decisions/2026-12-31-a-pools-runner-asks-a-cluster-through-kube.md)). Each call is sent once, within a longest wait, and one with no whole answer is away, but where its status, a 4xx other than 404, 408 and 429, says by itself that nothing was done. A Job is an attempt's by its labels and by the name that they give, never by its name alone. No time tells an end: a pod yet to begin runs, and so does what is not known here; and one that is not over is held, its Job gone or not. What a Secret holds is in no failure, and in no log line but the library's at `debug`, which only `FIRSTORDER_LOG` turns on. Held by MAP-006, by [`cluster.rs`](../../tests/runner/cluster.rs) and its modules, by the host's `a_call_that_a_busy_cluster_turns_away_is_sent_once`, and by review.
- **An attempt is a Job, and a Secret that the Job owns and that holds what it starts from; both have its one name, and the Job is made first.** So no attempt has two, a runner that dies between them leaves one that never begins and is listed, and no token that nobody finds. A start that cannot tell what it came to says that it started: the next list tells. Held by [`launcher.rs`](../../tests/runner/cluster/launcher.rs) and [`dying.rs`](../../tests/runner/cluster/dying.rs).
- **The Job is the one that the pool's chart admits,** made of the chart's own values: it names no user, since the image's own holds. Held by [`admitted.rs`](../../tests/runner/cluster/admitted.rs).
- **A removal takes the Job that was listed, by its uid, its pod first, and succeeds once nothing of the attempt is listed.** Held by `launcher.rs`.
- **A list waits 20 seconds at the most, a start 55 and a removal 35, so a round four minutes,** beside what the program takes. Held by [`waits.rs`](../../tests/runner/cluster/waits.rs).
- **A person is told once, at `warn`, of what no runner mends:** a pod that no machine took in ten minutes, and a Job that has the pool's labels and is no attempt's. Held by `waits.rs`.
