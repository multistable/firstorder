What the runner of a pool asks of a cluster, for the attempts that the pool runs there.

The module `src/cluster` of the crate `runner/`, whose [hub](../../AGENTS.md) its rules join.

## Rules

- **A cluster is asked through `kube` in `src/cluster` alone, which hands on no type of its** ([why](../../../../../docs/decisions/2026-12-31-a-pools-runner-asks-a-cluster-through-kube.md)). Each call is sent once, within a longest wait, and one with no whole answer is away, but where its status, a 4xx other than 404, 408 and 429, says by itself that nothing was done. A Job is an attempt's by its labels and by the name that they give, never by its name alone. No time tells an end: a pod yet to begin runs, and so does what is not known here; and one that is not over is held, its Job gone or not. What a Secret holds is in no failure, and in no log line but the library's at `debug`, which only `FIRSTORDER_LOG` turns on. Held by MAP-006, by [`cluster.rs`](../../tests/runner/cluster.rs) and its modules, by the host's `a_call_that_a_busy_cluster_turns_away_is_sent_once`, and by review.
- **An attempt is a Job, and a Secret that the Job owns and that holds what it starts from; both have its one name, and the Job is made first.** So no attempt has two, and a runner that dies between them leaves no token that nobody finds, but a Job whose session never begins. The list says of that one that it runs, so it holds its card until its deadline, or until its turn is stopped. A start that cannot tell what it came to says that it started: the next list tells. Held by [`launcher.rs`](../../tests/runner/cluster/launcher.rs) and [`dying.rs`](../../tests/runner/cluster/dying.rs).
- **The Job is the one that the pool's chart admits, made of the values (of a pool's sessions) that the chart wrote,** of which its rule is made too, so that neither moves alone. It names no user, since the image's own holds. A kind's own image is given no word, so that its own command runs, and the program's is given that of a scripted turn. Held by [`admitted.rs`](../../tests/runner/cluster/admitted.rs), which takes each rendered copy of the chart from its file to its rule, and by [`job.rs`](../../tests/runner/cluster/job.rs).
- **A removal takes the Job that was listed, by its uid, its pod first, and succeeds once nothing of the attempt is listed.** Held by `launcher.rs`.
- **A list waits 20 seconds at the most, a start 55 and a removal 35, so a round four minutes,** beside what the program takes. Held by [`waits.rs`](../../tests/runner/cluster/waits.rs).
- **A person is told once, at `warn`, of what no runner mends:** a pod that no machine took in ten minutes, one whose session has not begun ten minutes after one did, and a Job that has the pool's labels and is no attempt's. Of a pod, the line says what to do. Held by `waits.rs`.

## Language

Owns:

- **values (of a pool's sessions)**: what the pool's chart says that each session's Job is made of, as one file, `PoolSessions`: the program's own image; by kind of session, its account, any image of its own, its share of a machine, its Secrets and whether it may write its root; and, for every kind, the runtime class, the nodes, the taints and the annotations.

Never says: lane; ledger.
