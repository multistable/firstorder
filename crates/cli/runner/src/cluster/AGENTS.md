What the runner of a pool asks of a cluster, for the attempts that the pool runs there.

The module `src/cluster` of the crate `runner/`, whose [hub](../../AGENTS.md) its rules join.

## Rules

- **A cluster is asked through `kube` in `src/cluster` alone, which hands on no type of its** ([why](../../../../../docs/decisions/2026-12-31-a-pools-runner-asks-a-cluster-through-kube.md)). Each call is sent once, within a longest wait, and one with no whole answer is away, but where its status, a 4xx other than 404, 408 and 429, says by itself that nothing was done. A Job is an attempt's by its labels and by the name that they give, never by its name alone. No time tells an end: a pod yet to begin runs, and so does what is not known here; and one that is not over is held, its Job gone or not. What a Secret holds is in no failure, and in no log line but the library's at `debug`, which only `FIRSTORDER_LOG` turns on. Held by MAP-006, by [`cluster.rs`](../../tests/runner/cluster.rs) and its modules, by the host's `a_call_that_a_busy_cluster_turns_away_is_sent_once`, and by review.
